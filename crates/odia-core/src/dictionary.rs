//! Phonetic dictionary storage, reverse romanization, and candidate scoring.

use std::collections::HashMap;
use std::path::Path;

use crate::bundle::{BundleReader, DictEntry};
use crate::edit_distance::EditDistance;
use crate::soundex::Soundex;
use crate::types::Candidate;

pub struct Dictionary {
    definitive_words: HashMap<String, Vec<String>>,
    foreign_words: HashMap<String, Vec<String>>,
    abbreviation_words: HashMap<String, Vec<String>>,
    negative_words: HashMap<String, bool>,
    phonetic_dict: HashMap<String, Vec<DictEntry>>,
    all_known_words: HashMap<String, i32>,
    user_words: HashMap<String, Vec<String>>,
    rule_tables: HashMap<String, Vec<String>>,
    empty_rules: Vec<String>,
}

impl Default for Dictionary {
    fn default() -> Self {
        Self::new()
    }
}

impl Dictionary {
    pub fn new() -> Self {
        Self {
            definitive_words: HashMap::new(),
            foreign_words: HashMap::new(),
            abbreviation_words: HashMap::new(),
            negative_words: HashMap::new(),
            phonetic_dict: HashMap::new(),
            all_known_words: HashMap::new(),
            user_words: HashMap::new(),
            rule_tables: HashMap::new(),
            empty_rules: Vec::new(),
        }
    }

    pub fn load_binary_bundle<P: AsRef<Path>>(&mut self, path: P, ed_calc: &mut EditDistance) -> bool {
        match BundleReader::load_from_file(path, ed_calc) {
            Ok(bundle) => {
                self.definitive_words = bundle.definitive_words;
                self.foreign_words = bundle.foreign_words;
                self.abbreviation_words = bundle.abbreviation_words;
                self.negative_words = bundle.negative_words;
                self.phonetic_dict = bundle.phonetic_dict;
                self.all_known_words = bundle.all_known_words;
                self.rule_tables = bundle.rule_tables;
                true
            }
            Err(_) => false,
        }
    }

    pub fn load_binary_bytes(&mut self, bytes: &[u8], ed_calc: &mut EditDistance) -> bool {
        match BundleReader::load_from_bytes(bytes, ed_calc) {
            Ok(bundle) => {
                self.definitive_words = bundle.definitive_words;
                self.foreign_words = bundle.foreign_words;
                self.abbreviation_words = bundle.abbreviation_words;
                self.negative_words = bundle.negative_words;
                self.phonetic_dict = bundle.phonetic_dict;
                self.all_known_words = bundle.all_known_words;
                self.rule_tables = bundle.rule_tables;
                true
            }
            Err(_) => false,
        }
    }

    pub fn add_user_word(&mut self, english_key: &str, odia_word: &str) {
        self.user_words
            .entry(english_key.to_string())
            .or_default()
            .insert(0, odia_word.to_string());
    }

    pub fn get_definitive(&self, key: &str) -> Vec<String> {
        if let Some(uw) = self.user_words.get(key) {
            if !uw.is_empty() {
                return uw.clone();
            }
        }
        if let Some(dw) = self.definitive_words.get(key) {
            return dw.clone();
        }
        Vec::new()
    }

    pub fn get_foreign(&self, key: &str) -> Vec<String> {
        self.foreign_words.get(key).cloned().unwrap_or_default()
    }

    pub fn get_abbreviations(&self, key: &str) -> Vec<String> {
        self.abbreviation_words.get(key).cloned().unwrap_or_default()
    }

    pub fn is_negative(&self, word: &str) -> bool {
        self.negative_words.contains_key(word)
    }

    pub fn get_rule_table(&self, name: &str) -> &Vec<String> {
        self.rule_tables.get(name).unwrap_or(&self.empty_rules)
    }

    pub fn has_phonetic_word(&self, word: &str) -> Option<i32> {
        self.all_known_words.get(word).copied()
    }

    pub fn odia_to_roman(w: &str, prefer_gy: bool, prefer_x: bool) -> String {
        let chars: Vec<char> = w.chars().collect();
        let n = chars.len();
        let mut res = String::new();
        let mut i = 0;

        const VIRAMA: char = '\u{0B4D}';

        while i < n {
            // Special conjunct: ଜ୍ଞ (jnya / gya) -> 0x0B1C, 0x0B4D, 0x0B1E
            if chars[i] == '\u{0B1C}' && i + 2 < n && chars[i + 1] == VIRAMA && chars[i + 2] == '\u{0B1E}' {
                res.push_str(if prefer_gy { "gy" } else { "jny" });
                i += 3;
                if i < n {
                    if let Some(matra) = get_matra_str(chars[i]) {
                        res.push_str(matra);
                        i += 1;
                    }
                } else {
                    res.push('a');
                }
                continue;
            }

            // Special conjunct: କ୍ଷ (ksha / x) -> 0x0B15, 0x0B4D, 0x0B37
            if chars[i] == '\u{0B15}' && i + 2 < n && chars[i + 1] == VIRAMA && chars[i + 2] == '\u{0B37}' {
                res.push_str(if prefer_x { "x" } else { "ksh" });
                i += 3;
                if i < n {
                    if let Some(matra) = get_matra_str(chars[i]) {
                        res.push_str(matra);
                        i += 1;
                    }
                } else {
                    res.push('a');
                }
                continue;
            }

            let cp = chars[i];
            if let Some(vowel) = get_vowel_str(cp) {
                res.push_str(vowel);
                i += 1;
                continue;
            }

            if let Some(consonant) = get_consonant_str(cp) {
                res.push_str(consonant);
                if i + 1 < n {
                    let nxt = chars[i + 1];
                    if nxt == VIRAMA {
                        i += 2;
                    } else if let Some(matra) = get_matra_str(nxt) {
                        res.push_str(matra);
                        i += 2;
                    } else {
                        res.push('a');
                        i += 1;
                    }
                } else {
                    res.push('a');
                    i += 1;
                }
                continue;
            }

            if let Some(matra) = get_matra_str(cp) {
                res.push_str(matra);
                i += 1;
                continue;
            }

            i += 1;
        }

        res
    }

    pub fn lookup_phonetic(
        &self,
        query: &str,
        ed_calc: &EditDistance,
        max_results: usize,
    ) -> Vec<Candidate> {
        let lower_query = query.to_lowercase();
        let keys = Soundex::compute_candidate_keys(query);
        if keys.is_empty() {
            return Vec::new();
        }

        let mut best_freq: HashMap<String, i32> = HashMap::new();
        for key in &keys {
            if let Some(entries) = self.phonetic_dict.get(key) {
                for entry in entries {
                    if self.is_negative(&entry.word) {
                        continue;
                    }
                    let current = best_freq.entry(entry.word.clone()).or_insert(entry.frequency);
                    if entry.frequency > *current {
                        *current = entry.frequency;
                    }
                }
            }
        }

        if best_freq.is_empty() {
            return Vec::new();
        }

        let prefer_gy = lower_query.contains("gy");
        let prefer_x = lower_query.contains('x');

        let mut candidates = Vec::with_capacity(best_freq.len());

        for (word, freq) in best_freq {
            let roman = Self::odia_to_roman(&word, prefer_gy, prefer_x);
            let mut ed = ed_calc.calculate(&lower_query, &roman);

            if roman.ends_with('a') && !lower_query.ends_with('a') && !roman.is_empty() {
                let roman_trimmed = &roman[..roman.len() - 1];
                let ed_trimmed = ed_calc.calculate(&lower_query, roman_trimmed);
                ed = ed.min(ed_trimmed);
            }

            if prefer_gy {
                let roman_std = Self::odia_to_roman(&word, false, prefer_x);
                let ed_std = ed_calc.calculate(&lower_query, &roman_std);
                ed = ed.min(ed_std);
            }

            let mut score = if ed == 0 {
                200_000 + freq
            } else if ed == 1 {
                170_000 + (freq * 10) / 4
            } else if ed == 2 {
                140_000 + (freq * 5) / 9
            } else if ed <= 4 {
                100_000 + (freq * 100) / ((ed + 1) * (ed + 1))
            } else {
                continue;
            };

            // Capitalization hint bonuses
            for qc in query.chars() {
                if qc.is_ascii_uppercase() {
                    match qc {
                        'A' if word.contains('\u{0B3E}') => score += 50_000,
                        'T' if word.contains('\u{0B1F}') => score += 50_000,
                        'D' if word.contains('\u{0B21}') => score += 50_000,
                        'N' if word.contains('\u{0B23}') => score += 50_000,
                        'L' if word.contains('\u{0B33}') => score += 50_000,
                        'S' if word.contains('\u{0B37}') => score += 50_000,
                        _ => {}
                    }
                }
            }

            candidates.push(Candidate::new(word, score, ed, freq, "Dict"));
        }

        // Sort descending by score, then frequency
        candidates.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| b.frequency.cmp(&a.frequency))
        });

        // Deduplicate while preserving order
        let mut unique = Vec::new();
        let mut seen = HashMap::new();
        for c in candidates {
            if !seen.contains_key(&c.word) {
                seen.insert(c.word.clone(), true);
                unique.push(c);
                if unique.len() >= max_results {
                    break;
                }
            }
        }

        unique
    }
}

fn get_consonant_str(c: char) -> Option<&'static str> {
    match c {
        '\u{0B15}' => Some("k"),
        '\u{0B16}' => Some("kh"),
        '\u{0B17}' => Some("g"),
        '\u{0B18}' => Some("gh"),
        '\u{0B19}' => Some("ng"),
        '\u{0B1A}' => Some("ch"),
        '\u{0B1B}' => Some("ch"),
        '\u{0B1C}' => Some("j"),
        '\u{0B1D}' => Some("jh"),
        '\u{0B1E}' => Some("ny"),
        '\u{0B1F}' => Some("t"),
        '\u{0B20}' => Some("th"),
        '\u{0B21}' => Some("d"),
        '\u{0B22}' => Some("dh"),
        '\u{0B23}' => Some("n"),
        '\u{0B24}' => Some("t"),
        '\u{0B25}' => Some("th"),
        '\u{0B26}' => Some("d"),
        '\u{0B27}' => Some("dh"),
        '\u{0B28}' => Some("n"),
        '\u{0B2A}' => Some("p"),
        '\u{0B2B}' => Some("ph"),
        '\u{0B2C}' => Some("b"),
        '\u{0B2D}' => Some("bh"),
        '\u{0B2E}' => Some("m"),
        '\u{0B2F}' => Some("y"),
        '\u{0B30}' => Some("r"),
        '\u{0B32}' => Some("l"),
        '\u{0B33}' => Some("l"),
        '\u{0B35}' => Some("v"),
        '\u{0B36}' => Some("sh"),
        '\u{0B37}' => Some("sh"),
        '\u{0B38}' => Some("s"),
        '\u{0B39}' => Some("h"),
        '\u{0B5C}' => Some("d"),
        '\u{0B5D}' => Some("dh"),
        '\u{0B5F}' => Some("y"),
        '\u{0B71}' => Some("w"),
        _ => None,
    }
}

fn get_vowel_str(c: char) -> Option<&'static str> {
    match c {
        '\u{0B05}' => Some("a"),
        '\u{0B06}' => Some("a"),
        '\u{0B07}' => Some("i"),
        '\u{0B08}' => Some("i"),
        '\u{0B09}' => Some("u"),
        '\u{0B0A}' => Some("u"),
        '\u{0B0B}' => Some("ru"),
        '\u{0B0F}' => Some("e"),
        '\u{0B10}' => Some("ai"),
        '\u{0B13}' => Some("o"),
        '\u{0B14}' => Some("au"),
        _ => None,
    }
}

fn get_matra_str(c: char) -> Option<&'static str> {
    match c {
        '\u{0B3E}' => Some("a"),
        '\u{0B3F}' => Some("i"),
        '\u{0B40}' => Some("i"),
        '\u{0B41}' => Some("u"),
        '\u{0B42}' => Some("u"),
        '\u{0B43}' => Some("ru"),
        '\u{0B47}' => Some("e"),
        '\u{0B48}' => Some("ai"),
        '\u{0B4B}' => Some("o"),
        '\u{0B4C}' => Some("au"),
        '\u{0B02}' => Some("n"),
        '\u{0B03}' => Some("h"),
        '\u{0B01}' => Some("n"),
        _ => None,
    }
}
