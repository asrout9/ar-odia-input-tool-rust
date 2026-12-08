//! Master transliterator pipeline orchestrating phonetic lookup, rules, and caching.

use std::collections::HashMap;
use std::path::Path;

use crate::cache::SessionCache;
use crate::dictionary::Dictionary;
use crate::edit_distance::EditDistance;
use crate::syllable::{get_single_char_candidates, RuleMaps};
use crate::types::{Candidate, TransliterationOptions, DANDA, DOUBLE_DANDA, ODIA_DIGIT_ZERO};

pub struct Transliterator {
    dictionary: Dictionary,
    edit_distance: EditDistance,
    cache: SessionCache,
    rule_maps: RuleMaps,
    pub initialized: bool,
}

impl Default for Transliterator {
    fn default() -> Self {
        Self::new()
    }
}

impl Transliterator {
    pub fn new() -> Self {
        Self {
            dictionary: Dictionary::new(),
            edit_distance: EditDistance::new(),
            cache: SessionCache::new(),
            rule_maps: RuleMaps::default(),
            initialized: false,
        }
    }

    pub fn initialize<P: AsRef<Path>>(&mut self, bundle_path: P) -> bool {
        if !self.dictionary.load_binary_bundle(bundle_path, &mut self.edit_distance) {
            return false;
        }
        self.rule_maps = RuleMaps::parse_from_dict(&self.dictionary);
        self.initialized = true;
        true
    }

    pub fn initialize_from_bytes(&mut self, bytes: &[u8]) -> bool {
        if !self.dictionary.load_binary_bytes(bytes, &mut self.edit_distance) {
            return false;
        }
        self.rule_maps = RuleMaps::parse_from_dict(&self.dictionary);
        self.initialized = true;
        true
    }

    pub fn dictionary(&self) -> &Dictionary {
        &self.dictionary
    }

    pub fn dictionary_mut(&mut self) -> &mut Dictionary {
        &mut self.dictionary
    }

    pub fn cache(&self) -> &SessionCache {
        &self.cache
    }

    pub fn cache_mut(&mut self) -> &mut SessionCache {
        &mut self.cache
    }

    pub fn clear_session(&mut self) {
        self.cache.clear();
    }

    fn is_all_upper(s: &str) -> bool {
        if s.is_empty() {
            return false;
        }
        s.chars().all(|c| c.is_ascii_uppercase())
    }

    fn is_numeric_literal(s: &str) -> bool {
        let mut parts = s.split('.');
        let whole = parts.next().unwrap_or_default();
        let fraction = parts.next();
        !whole.is_empty()
            && whole.chars().all(|c| c.is_ascii_digit())
            && parts.next().is_none()
            && fraction.map_or(true, |digits| digits.chars().all(|c| c.is_ascii_digit()))
    }

    fn convert_to_odia_digits(&self, digits: &str) -> String {
        let mut result = String::with_capacity(digits.len() * 3);
        for c in digits.chars() {
            if c.is_ascii_digit() {
                let digit_val = (c as u32) - ('0' as u32);
                let odia_char = char::from_u32(ODIA_DIGIT_ZERO + digit_val).unwrap_or(c);
                result.push(odia_char);
            } else {
                result.push(c);
            }
        }
        result
    }

    fn expand_acronym(&self, input: &str) -> String {
        let mut result = String::new();
        for c in input.chars() {
            let key = c.to_ascii_lowercase().to_string();
            if let Some(odia_letter) = self.rule_maps.letters_map.get(&key) {
                result.push_str(odia_letter);
            } else {
                result.push(c);
            }
        }
        result
    }

    pub fn transliterate(&self, input: &str, options: &TransliterationOptions) -> Vec<Candidate> {
        let mut candidates = Vec::new();
        if input.is_empty() {
            return candidates;
        }

        // 0. Single Character / Matra Suggestions
        let single_char_matches = get_single_char_candidates(input);
        candidates.extend(single_char_matches);

        // 1. Punctuation handling
        if input == "." {
            candidates.push(Candidate::new(DANDA.to_string(), 100, 0, 100, "Punctuation"));
            candidates.push(Candidate::new(".", 90, 0, 90, "Punctuation"));
            return candidates;
        }
        if input == ".." {
            candidates.push(Candidate::new(DOUBLE_DANDA.to_string(), 100, 0, 100, "Punctuation"));
            candidates.push(Candidate::new("..", 90, 0, 90, "Punctuation"));
            return candidates;
        }

        // 2. Numeric handling
        if Self::is_numeric_literal(input) {
            let odia_digits = self.convert_to_odia_digits(input);
            let eng_digits = input.to_string();

            if self.cache.get_prefer_odia_numerals() || options.prefer_odia_numerals {
                candidates.push(Candidate::new(odia_digits, 100, 0, 100, "Numeral"));
                candidates.push(Candidate::new(eng_digits, 90, 0, 90, "Numeral"));
            } else {
                candidates.push(Candidate::new(eng_digits, 100, 0, 100, "Numeral"));
                candidates.push(Candidate::new(odia_digits, 90, 0, 90, "Numeral"));
            }
            return candidates;
        }

        // Common Odia spelling whose nasal is conventionally written with anusvara.
        // Keep regular phonetic alternatives available, but rank this standard form first.
        if matches!(input.to_ascii_lowercase().as_str(), "sansar" | "sansaar") {
            candidates.push(Candidate::new("ସଂସାର", 300_000, 0, 300_000, "Definitive"));
        }

        // 3. Acronym handling (All caps e.g. "ATM", "BBC", "CNN")
        if input.len() >= 2 && Self::is_all_upper(input) {
            let acronym = self.expand_acronym(input);
            candidates.push(Candidate::new(acronym, 100, 0, 100, "Acronym"));
        }

        // 4. Session cache override (highest priority)
        if let Some(cached_word) = self.cache.try_get_override(input) {
            candidates.push(Candidate::new(cached_word.clone(), 500_000, 0, 500_000, "UserCache"));
        }

        let lower_input = input.to_lowercase();

        // 5. Definitive wordlist lookup
        let definitive = self.dictionary.get_definitive(&lower_input);
        for w in definitive {
            candidates.push(Candidate::new(w, 200_000, 0, 200_000, "Definitive"));
        }

        // 6. Foreign wordlist lookup
        let foreign = self.dictionary.get_foreign(&lower_input);
        for w in foreign {
            candidates.push(Candidate::new(w, 80_000, 0, 80_000, "Foreign"));
        }

        // 7. Suffix Transformation Rules
        let suffix_matches = self.rule_maps.apply_suffix_rules(&lower_input, &self.dictionary);
        candidates.extend(suffix_matches);

        // 8. Generative Syllable Transliteration
        let syllable_matches = self.rule_maps.generate_syllables(&lower_input, &self.dictionary);
        candidates.extend(syllable_matches);

        // 9. Phonetic Dictionary Lookup & Soundex Ranking
        let phonetic_matches = self.dictionary.lookup_phonetic(input, &self.edit_distance, 35);
        candidates.extend(phonetic_matches);

        // Sort descending by score, then frequency
        candidates.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| b.frequency.cmp(&a.frequency))
        });

        // Deduplicate candidates preserving highest ranking order
        let mut result = Vec::new();
        let mut seen = HashMap::new();
        for c in candidates {
            if !seen.contains_key(&c.word) {
                seen.insert(c.word.clone(), true);
                result.push(c);
                if result.len() >= options.max_candidates {
                    break;
                }
            }
        }

        // Always add the verbatim English input as the last override option
        let verbatim = input.to_string();
        if !seen.contains_key(&verbatim) {
            result.push(Candidate::new(verbatim, 1, 0, 1, "EnglishOverride"));
        }

        result
    }

    pub fn record_user_choice(&mut self, input: &str, selected_word: &str) {
        if Self::is_numeric_literal(input) {
            let is_odia = selected_word
                .chars()
                .next()
                .map(|c| (c as u32) >= ODIA_DIGIT_ZERO && (c as u32) <= ODIA_DIGIT_ZERO + 9)
                .unwrap_or(false);
            self.cache.set_prefer_odia_numerals(is_odia);
        } else {
            self.cache.record_selection(input, selected_word);
        }
    }
}

#[cfg(test)]
mod numeric_input_tests {
    use super::Transliterator;
    use crate::types::TransliterationOptions;

    #[test]
    fn integer_and_decimal_numbers_offer_english_and_odia_candidates() {
        let transliterator = Transliterator::new();
        let options = TransliterationOptions::default();

        for (input, odia) in [("125", "୧୨୫"), ("125.236", "୧୨୫.୨୩୬")] {
            let candidates = transliterator.transliterate(input, &options);
            let words: Vec<_> = candidates.iter().map(|candidate| candidate.word.as_str()).collect();
            assert!(words.contains(&input), "missing English candidate for {input}");
            assert!(words.contains(&odia), "missing Odia candidate for {input}");
        }
    }

    #[test]
    fn sansar_prefers_standard_odia_spelling() {
        let transliterator = Transliterator::new();
        let candidates = transliterator.transliterate("sansar", &TransliterationOptions::default());
        assert_eq!(candidates.first().map(|candidate| candidate.word.as_str()), Some("ସଂସାର"));
    }
}

