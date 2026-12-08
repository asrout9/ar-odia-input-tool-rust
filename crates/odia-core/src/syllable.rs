//! Generative syllable engine and suffix rule processor.

use std::collections::HashMap;

use crate::dictionary::Dictionary;
use crate::types::{Candidate, VIRAMA};

pub fn token_to_unicode(token: &str) -> &'static str {
    match token {
        "candrabindu" => "\u{0B01}",
        "anusvara" => "\u{0B02}",
        "visarga" => "\u{0B03}",
        "a" => "\u{0B05}",
        "aa" => "\u{0B06}",
        "i" => "\u{0B07}",
        "ii" => "\u{0B08}",
        "u" => "\u{0B09}",
        "uu" => "\u{0B0A}",
        "vocalicr" => "\u{0B0B}",
        "e" => "\u{0B0F}",
        "ai" => "\u{0B10}",
        "o" => "\u{0B13}",
        "au" => "\u{0B14}",
        "ka" => "\u{0B15}",
        "kha" => "\u{0B16}",
        "ga" => "\u{0B17}",
        "gha" => "\u{0B18}",
        "nga" => "\u{0B19}",
        "ca" => "\u{0B1A}",
        "cha" => "\u{0B1B}",
        "ja" => "\u{0B1C}",
        "jha" => "\u{0B1D}",
        "nya" => "\u{0B1E}",
        "tta" => "\u{0B1F}",
        "ttha" => "\u{0B20}",
        "dda" => "\u{0B21}",
        "ddha" => "\u{0B22}",
        "nna" => "\u{0B23}",
        "ta" => "\u{0B24}",
        "tha" => "\u{0B25}",
        "da" => "\u{0B26}",
        "dha" => "\u{0B27}",
        "na" => "\u{0B28}",
        "pa" => "\u{0B2A}",
        "pha" => "\u{0B2B}",
        "ba" => "\u{0B2C}",
        "bha" => "\u{0B2D}",
        "ma" => "\u{0B2E}",
        "ya" => "\u{0B2F}",
        "ra" => "\u{0B30}",
        "la" => "\u{0B32}",
        "lla" => "\u{0B33}",
        "va" => "\u{0B35}",
        "sha" => "\u{0B36}",
        "ssa" => "\u{0B37}",
        "sa" => "\u{0B38}",
        "ha" => "\u{0B39}",
        "signaa" => "\u{0B3E}",
        "signi" => "\u{0B3F}",
        "signii" => "\u{0B40}",
        "signu" => "\u{0B41}",
        "signuu" => "\u{0B42}",
        "signvocalicr" => "\u{0B43}",
        "signe" => "\u{0B47}",
        "signai" => "\u{0B48}",
        "signo" => "\u{0B4B}",
        "signau" => "\u{0B4C}",
        "virama" => "\u{0B4D}",
        "dddha" => "\u{0B5C}",
        "rha" => "\u{0B5D}",
        "yya" => "\u{0B5F}",
        "oriyawa" => "\u{0B71}",
        "jnya" => "\u{0B1C}\u{0B4D}\u{0B1E}", // ଜ୍ଞ
        "kssa" => "\u{0B15}\u{0B4D}\u{0B37}", // କ୍ଷ
        "tra" => "\u{0B24}\u{0B4D}\u{0B30}",   // ତ୍ର
        "shra" => "\u{0B36}\u{0B4D}\u{0B30}", // ଶ୍ର
        "shrii" => "\u{0B36}\u{0B4D}\u{0B30}\u{0B40}", // ଶ୍ରୀ
        "om" => "\u{0B13}\u{0B01}",         // ଓଁ
        "blank" => "",
        _ => "",
    }
}

pub fn parse_token_expression(expr: &str) -> String {
    let mut result = String::new();
    for token in expr.split('+') {
        let t = token.trim();
        result.push_str(token_to_unicode(t));
    }
    result
}

pub fn get_single_char_candidates(input: &str) -> Vec<Candidate> {
    struct Mapping {
        key: &'static str,
        items: &'static [(&'static str, &'static str)],
    }

    static MAPPINGS: &[Mapping] = &[
        Mapping { key: "a", items: &[("\u{0B05}", "Vowel"), ("\u{0B3E}", "Matra"), ("\u{0B06}", "Vowel")] },
        Mapping { key: "A", items: &[("\u{0B06}", "Vowel"), ("\u{0B3E}", "Matra"), ("\u{0B05}", "Vowel")] },
        Mapping { key: "aa", items: &[("\u{0B06}", "Vowel"), ("\u{0B3E}", "Matra"), ("\u{0B05}", "Vowel")] },
        Mapping { key: "i", items: &[("\u{0B07}", "Vowel"), ("\u{0B3F}", "Matra"), ("\u{0B40}", "Matra"), ("\u{0B08}", "Vowel")] },
        Mapping { key: "I", items: &[("\u{0B08}", "Vowel"), ("\u{0B40}", "Matra"), ("\u{0B3F}", "Matra"), ("\u{0B07}", "Vowel")] },
        Mapping { key: "ee", items: &[("\u{0B08}", "Vowel"), ("\u{0B40}", "Matra"), ("\u{0B3F}", "Matra"), ("\u{0B07}", "Vowel")] },
        Mapping { key: "u", items: &[("\u{0B09}", "Vowel"), ("\u{0B41}", "Matra"), ("\u{0B42}", "Matra"), ("\u{0B0A}", "Vowel")] },
        Mapping { key: "U", items: &[("\u{0B0A}", "Vowel"), ("\u{0B42}", "Matra"), ("\u{0B41}", "Matra"), ("\u{0B09}", "Vowel")] },
        Mapping { key: "oo", items: &[("\u{0B0A}", "Vowel"), ("\u{0B42}", "Matra"), ("\u{0B41}", "Matra"), ("\u{0B09}", "Vowel")] },
        Mapping { key: "e", items: &[("\u{0B0F}", "Vowel"), ("\u{0B47}", "Matra"), ("\u{0B48}", "Matra"), ("\u{0B10}", "Vowel")] },
        Mapping { key: "E", items: &[("\u{0B0F}", "Vowel"), ("\u{0B47}", "Matra"), ("\u{0B48}", "Matra")] },
        Mapping { key: "ai", items: &[("\u{0B10}", "Vowel"), ("\u{0B48}", "Matra"), ("\u{0B0F}", "Vowel")] },
        Mapping { key: "o", items: &[("\u{0B13}", "Vowel"), ("\u{0B4B}", "Matra"), ("\u{0B4C}", "Matra"), ("\u{0B14}", "Vowel")] },
        Mapping { key: "O", items: &[("\u{0B13}", "Vowel"), ("\u{0B4B}", "Matra"), ("\u{0B14}", "Vowel"), ("\u{0B4C}", "Matra")] },
        Mapping { key: "au", items: &[("\u{0B14}", "Vowel"), ("\u{0B4C}", "Matra")] },
        Mapping { key: "ou", items: &[("\u{0B14}", "Vowel"), ("\u{0B4C}", "Matra")] },
        Mapping { key: "r", items: &[("\u{0B30}", "Consonant"), ("\u{0B30}\u{0B4D}", "Conjunct"), ("\u{0B4D}\u{0B30}", "Conjunct"), ("\u{0B43}", "Matra"), ("\u{0B0B}", "Vowel")] },
        Mapping { key: "R", items: &[("\u{0B0B}", "Vowel"), ("\u{0B43}", "Matra"), ("\u{0B30}", "Consonant"), ("\u{0B30}\u{0B4D}", "Conjunct")] },
        Mapping { key: "ri", items: &[("\u{0B0B}", "Vowel"), ("\u{0B43}", "Matra"), ("\u{0B30}\u{0B41}", "Syllable"), ("\u{0B30}\u{0B3F}", "Syllable")] },
        Mapping { key: "ru", items: &[("\u{0B0B}", "Vowel"), ("\u{0B43}", "Matra"), ("\u{0B30}\u{0B41}", "Syllable"), ("\u{0B28}\u{0B43}", "Dict")] },
        Mapping { key: "k", items: &[("\u{0B15}", "Consonant"), ("\u{0B15}\u{0B4D}", "Virama"), ("\u{0B16}", "Consonant")] },
        Mapping { key: "K", items: &[("\u{0B16}", "Consonant"), ("\u{0B16}\u{0B4D}", "Virama"), ("\u{0B15}", "Consonant")] },
        Mapping { key: "kh", items: &[("\u{0B16}", "Consonant"), ("\u{0B16}\u{0B4D}", "Virama")] },
        Mapping { key: "g", items: &[("\u{0B17}", "Consonant"), ("\u{0B17}\u{0B4D}", "Virama"), ("\u{0B18}", "Consonant")] },
        Mapping { key: "G", items: &[("\u{0B18}", "Consonant"), ("\u{0B18}\u{0B4D}", "Virama"), ("\u{0B17}", "Consonant")] },
        Mapping { key: "gh", items: &[("\u{0B18}", "Consonant"), ("\u{0B18}\u{0B4D}", "Virama")] },
        Mapping { key: "c", items: &[("\u{0B1A}", "Consonant"), ("\u{0B1A}\u{0B4D}", "Virama"), ("\u{0B1B}", "Consonant")] },
        Mapping { key: "C", items: &[("\u{0B1B}", "Consonant"), ("\u{0B1B}\u{0B4D}", "Virama"), ("\u{0B1A}", "Consonant")] },
        Mapping { key: "ch", items: &[("\u{0B1A}", "Consonant"), ("\u{0B1B}", "Consonant"), ("\u{0B1A}\u{0B4D}", "Virama")] },
        Mapping { key: "chh", items: &[("\u{0B1B}", "Consonant"), ("\u{0B1B}\u{0B4D}", "Virama")] },
        Mapping { key: "j", items: &[("\u{0B1C}", "Consonant"), ("\u{0B1C}\u{0B4D}", "Virama"), ("\u{0B1D}", "Consonant")] },
        Mapping { key: "J", items: &[("\u{0B1D}", "Consonant"), ("\u{0B1D}\u{0B4D}", "Virama"), ("\u{0B1C}", "Consonant")] },
        Mapping { key: "jh", items: &[("\u{0B1D}", "Consonant"), ("\u{0B1D}\u{0B4D}", "Virama")] },
        Mapping { key: "t", items: &[("\u{0B24}", "Consonant"), ("\u{0B24}\u{0B4D}", "Virama"), ("\u{0B1F}", "Consonant"), ("\u{0B25}", "Consonant")] },
        Mapping { key: "T", items: &[("\u{0B1F}", "Consonant"), ("\u{0B1F}\u{0B4D}", "Virama"), ("\u{0B20}", "Consonant"), ("\u{0B24}", "Consonant")] },
        Mapping { key: "th", items: &[("\u{0B25}", "Consonant"), ("\u{0B20}", "Consonant"), ("\u{0B25}\u{0B4D}", "Virama")] },
        Mapping { key: "Th", items: &[("\u{0B20}", "Consonant"), ("\u{0B20}\u{0B4D}", "Virama")] },
        Mapping { key: "d", items: &[("\u{0B26}", "Consonant"), ("\u{0B26}\u{0B4D}", "Virama"), ("\u{0B21}", "Consonant"), ("\u{0B27}", "Consonant")] },
        Mapping { key: "D", items: &[("\u{0B21}", "Consonant"), ("\u{0B21}\u{0B4D}", "Virama"), ("\u{0B22}", "Consonant"), ("\u{0B26}", "Consonant")] },
        Mapping { key: "dh", items: &[("\u{0B27}", "Consonant"), ("\u{0B22}", "Consonant"), ("\u{0B27}\u{0B4D}", "Virama")] },
        Mapping { key: "Dh", items: &[("\u{0B22}", "Consonant"), ("\u{0B22}\u{0B4D}", "Virama")] },
        Mapping { key: "n", items: &[("\u{0B28}", "Consonant"), ("\u{0B28}\u{0B4D}", "Virama"), ("\u{0B23}", "Consonant"), ("\u{0B02}", "Anusvara"), ("\u{0B01}", "Candrabindu")] },
        Mapping { key: "N", items: &[("\u{0B23}", "Consonant"), ("\u{0B23}\u{0B4D}", "Virama"), ("\u{0B28}", "Consonant"), ("\u{0B02}", "Anusvara")] },
        Mapping { key: "p", items: &[("\u{0B2A}", "Consonant"), ("\u{0B2A}\u{0B4D}", "Virama"), ("\u{0B2B}", "Consonant")] },
        Mapping { key: "P", items: &[("\u{0B2B}", "Consonant"), ("\u{0B2B}\u{0B4D}", "Virama"), ("\u{0B2A}", "Consonant")] },
        Mapping { key: "ph", items: &[("\u{0B2B}", "Consonant"), ("\u{0B2B}\u{0B4D}", "Virama")] },
        Mapping { key: "b", items: &[("\u{0B2C}", "Consonant"), ("\u{0B2C}\u{0B4D}", "Virama"), ("\u{0B2D}", "Consonant")] },
        Mapping { key: "B", items: &[("\u{0B2D}", "Consonant"), ("\u{0B2D}\u{0B4D}", "Virama"), ("\u{0B2C}", "Consonant")] },
        Mapping { key: "bh", items: &[("\u{0B2D}", "Consonant"), ("\u{0B2D}\u{0B4D}", "Virama")] },
        Mapping { key: "m", items: &[("\u{0B2E}", "Consonant"), ("\u{0B2E}\u{0B4D}", "Virama"), ("\u{0B02}", "Anusvara"), ("\u{0B01}", "Candrabindu")] },
        Mapping { key: "M", items: &[("\u{0B02}", "Anusvara"), ("\u{0B01}", "Candrabindu"), ("\u{0B2E}", "Consonant")] },
        Mapping { key: "y", items: &[("\u{0B2F}", "Consonant"), ("\u{0B5F}", "Consonant"), ("\u{0B4D}\u{0B5F}", "Conjunct")] },
        Mapping { key: "Y", items: &[("\u{0B5F}", "Consonant"), ("\u{0B2F}", "Consonant")] },
        Mapping { key: "l", items: &[("\u{0B32}", "Consonant"), ("\u{0B33}", "Consonant"), ("\u{0B32}\u{0B4D}", "Virama")] },
        Mapping { key: "L", items: &[("\u{0B33}", "Consonant"), ("\u{0B33}\u{0B4D}", "Virama"), ("\u{0B32}", "Consonant")] },
        Mapping { key: "s", items: &[("\u{0B38}", "Consonant"), ("\u{0B38}\u{0B4D}", "Virama"), ("\u{0B36}", "Consonant"), ("\u{0B37}", "Consonant")] },
        Mapping { key: "S", items: &[("\u{0B36}", "Consonant"), ("\u{0B36}\u{0B4D}", "Virama"), ("\u{0B37}", "Consonant"), ("\u{0B38}", "Consonant")] },
        Mapping { key: "sh", items: &[("\u{0B36}", "Consonant"), ("\u{0B37}", "Consonant"), ("\u{0B36}\u{0B4D}", "Virama")] },
        Mapping { key: "shh", items: &[("\u{0B37}", "Consonant"), ("\u{0B37}\u{0B4D}", "Virama")] },
        Mapping { key: "h", items: &[("\u{0B39}", "Consonant"), ("\u{0B4D}", "Virama"), ("\u{0B03}", "Visarga"), ("\u{0B39}\u{0B4D}", "Virama")] },
        Mapping { key: "H", items: &[("\u{0B03}", "Visarga"), ("\u{0B4D}", "Virama"), ("\u{0B39}", "Consonant")] },
        Mapping { key: "v", items: &[("\u{0B2D}", "Consonant"), ("\u{0B71}", "Consonant"), ("\u{0B2C}", "Consonant")] },
        Mapping { key: "w", items: &[("\u{0B71}", "Consonant"), ("\u{0B13}", "Vowel"), ("\u{0B2C}", "Consonant")] },
        Mapping { key: "x", items: &[("\u{0B15}\u{0B4D}\u{0B37}", "Conjunct"), ("\u{0B15}\u{0B4D}\u{0B37}\u{0B4D}", "Conjunct")] },
        Mapping { key: "z", items: &[("\u{0B1C}", "Consonant"), ("\u{0B1C}\u{0B4D}", "Virama")] },
        Mapping { key: "gy", items: &[("\u{0B1C}\u{0B4D}\u{0B1E}", "Conjunct"), ("\u{0B17}\u{0B4D}\u{0B5F}", "Conjunct")] },
        Mapping { key: "jn", items: &[("\u{0B1C}\u{0B4D}\u{0B1E}", "Conjunct"), ("\u{0B1C}\u{0B4D}\u{0B28}", "Conjunct")] },
        Mapping { key: "ksh", items: &[("\u{0B15}\u{0B4D}\u{0B37}", "Conjunct")] },
        Mapping { key: "tr", items: &[("\u{0B24}\u{0B4D}\u{0B30}", "Conjunct")] },
    ];

    for m in MAPPINGS {
        if m.key == input {
            let mut list = Vec::with_capacity(m.items.len());
            let mut base_score = 300_000;
            for (word, tag) in m.items {
                list.push(Candidate::new(*word, base_score, 0, base_score, *tag));
                base_score -= 1_000;
            }
            return list;
        }
    }

    Vec::new()
}

#[derive(Default)]
pub struct RuleMaps {
    pub letters_map: HashMap<String, String>,
    pub consonants_map: HashMap<String, Vec<String>>,
    pub vowel_signs_map: HashMap<String, Vec<String>>,
    pub ind_vowels_map: HashMap<String, Vec<String>>,
    pub conjuncts_map: HashMap<String, Vec<String>>,
    pub extenders_map: HashMap<String, String>,
    pub suffixes_rules: Vec<(String, String)>,
}

impl RuleMaps {
    pub fn parse_from_dict(dict: &Dictionary) -> Self {
        let mut rm = Self::default();

        // 1. Letters
        for line in dict.get_rule_table("Letters") {
            if let Some(space_pos) = line.find(' ') {
                let key = &line[..space_pos];
                let expr = &line[space_pos + 1..];
                rm.letters_map.insert(key.to_string(), parse_token_expression(expr));
            }
        }

        // 2. Consonants
        for line in dict.get_rule_table("Consonants") {
            if let Some(space_pos) = line.find(' ') {
                let key = &line[..space_pos];
                let val_str = &line[space_pos + 1..];
                let mut opts = Vec::new();
                for opt in val_str.split(',') {
                    opts.push(parse_token_expression(opt.trim()));
                }
                rm.consonants_map.insert(key.to_string(), opts);
            }
        }

        // 3. VowelSigns
        for line in dict.get_rule_table("VowelSigns") {
            if let Some(space_pos) = line.find(' ') {
                let key = &line[..space_pos];
                let val_str = &line[space_pos + 1..];
                let mut opts = Vec::new();
                for opt in val_str.split(',') {
                    opts.push(parse_token_expression(opt.trim()));
                }
                rm.vowel_signs_map.insert(key.to_string(), opts);
            }
        }

        // 4. IndependentVowels
        for line in dict.get_rule_table("IndependentVowels") {
            if let Some(space_pos) = line.find(' ') {
                let key = &line[..space_pos];
                let val_str = &line[space_pos + 1..];
                let mut opts = Vec::new();
                for opt in val_str.split(',') {
                    opts.push(parse_token_expression(opt.trim()));
                }
                rm.ind_vowels_map.insert(key.to_string(), opts);
            }
        }

        // 5. Conjuncts
        for line in dict.get_rule_table("Conjuncts") {
            if let Some(space_pos) = line.find(' ') {
                let key = &line[..space_pos];
                let val_str = &line[space_pos + 1..];
                let mut opts = Vec::new();
                for opt in val_str.split(',') {
                    opts.push(parse_token_expression(opt.trim()));
                }
                rm.conjuncts_map.insert(key.to_string(), opts);
            }
        }

        // 6. Extenders
        for line in dict.get_rule_table("Extenders") {
            if let Some(space_pos) = line.find(' ') {
                let key = &line[..space_pos];
                let expr = &line[space_pos + 1..];
                rm.extenders_map.insert(key.to_string(), parse_token_expression(expr));
            }
        }

        // 7. Suffixes
        for line in dict.get_rule_table("Suffixes") {
            let sep_pos = line.find('\t').or_else(|| line.find(' '));
            if let Some(pos) = sep_pos {
                let key = &line[..pos];
                let odia_sfx = line[pos + 1..].trim();
                if !odia_sfx.is_empty() {
                    rm.suffixes_rules.push((key.to_string(), odia_sfx.to_string()));
                }
            }
        }

        rm
    }

    pub fn generate_syllables(&self, input: &str, dict: &Dictionary) -> Vec<Candidate> {
        if input.is_empty() {
            return Vec::new();
        }

        let lower = input.to_lowercase();
        let bytes = lower.as_bytes();
        let len = bytes.len();

        let is_vowel = |b: u8| -> bool {
            b == b'a' || b == b'e' || b == b'i' || b == b'o' || b == b'u'
        };

        let is_vowel_sign_start = |pos: usize| -> bool {
            if pos >= len {
                return false;
            }
            let b = bytes[pos];
            if is_vowel(b) {
                return true;
            }
            if b == b'r' && pos + 1 < len && (bytes[pos + 1] == b'u' || bytes[pos + 1] == b'i') {
                return true;
            }
            false
        };

        #[derive(Clone)]
        struct Path {
            text: String,
            score: i32,
        }

        let mut paths = vec![Path {
            text: String::new(),
            score: 0,
        }];
        let mut i = 0;

        while i < len {
            let mut next_paths: Vec<Path> = Vec::with_capacity(paths.len() * 3);

            // Case A: Independent Vowel (start of word or right after another vowel)
            let can_be_ind_vowel = i == 0 || is_vowel(bytes[i - 1]);
            let mut matched_ind_vowel = false;

            if can_be_ind_vowel {
                let max_k = 3.min(len - i);
                for vk in (1..=max_k).rev() {
                    let sub = &lower[i..i + vk];
                    let is_at_end = i + vk == len;

                    let mut opt_entry = None;
                    if i == 0 {
                        let query = format!("^{}", sub);
                        opt_entry = self.ind_vowels_map.get(&query);
                    }
                    if opt_entry.is_none() && is_at_end {
                        let query = format!("{}$", sub);
                        opt_entry = self.ind_vowels_map.get(&query);
                    }
                    if opt_entry.is_none() {
                        opt_entry = self.ind_vowels_map.get(sub);
                    }

                    if let Some(entries) = opt_entry {
                        if !entries.is_empty() {
                            matched_ind_vowel = true;
                            for p in &paths {
                                for (vi, v_char) in entries.iter().take(2).enumerate() {
                                    let mut new_text = p.text.clone();
                                    new_text.push_str(v_char);
                                    next_paths.push(Path {
                                        text: new_text,
                                        score: p.score + if vi == 0 { 10 } else { 5 },
                                    });
                                }
                            }
                            i += vk;
                            break;
                        }
                    }
                }
            }

            if matched_ind_vowel {
                paths = next_paths;
                continue;
            }

            // Case B: Consonants / Conjuncts
            let mut matched_consonant = false;
            let max_ck = 4.min(len - i);

            for ck in (1..=max_ck).rev() {
                let c_sub = &lower[i..i + ck];
                let after_c = i + ck;
                let followed_by_vowel = after_c < len && is_vowel_sign_start(after_c);
                let is_at_end = after_c == len;

                if followed_by_vowel {
                    if let Some(consonants) = self.consonants_map.get(c_sub) {
                        if !consonants.is_empty() {
                            matched_consonant = true;

                            let max_vk = 3.min(len - after_c);
                            for vk in (1..=max_vk).rev() {
                                let v_sub = &lower[after_c..after_c + vk];
                                let is_vowel_at_end = after_c + vk == len;

                                let mut opt_v = None;
                                if is_vowel_at_end {
                                    let query = format!("{}$", v_sub);
                                    opt_v = self.vowel_signs_map.get(&query);
                                }
                                if opt_v.is_none() {
                                    opt_v = self.vowel_signs_map.get(v_sub);
                                }

                                if let Some(v_signs) = opt_v {
                                    if !v_signs.is_empty() {
                                        for p in &paths {
                                            for (ci, c_odia) in consonants.iter().take(2).enumerate() {
                                                let c_bonus = if ci == 0 { 10 } else { 8 };

                                                for (vi, v_odia) in v_signs.iter().enumerate() {
                                                    let mut v_bonus = if vi == 0 { 10 } else { 5 };
                                                    if v_sub == "a" {
                                                        if is_vowel_at_end {
                                                            v_bonus = if v_odia.is_empty() { 8 } else { 10 };
                                                        } else {
                                                            v_bonus = if v_odia.is_empty() { 10 } else { 8 };
                                                        }
                                                    }

                                                    let mut new_text = p.text.clone();
                                                    new_text.push_str(c_odia);
                                                    new_text.push_str(v_odia);

                                                    next_paths.push(Path {
                                                        text: new_text,
                                                        score: p.score + c_bonus + v_bonus,
                                                    });
                                                }
                                            }
                                        }
                                        i = after_c + vk;
                                        break;
                                    }
                                }
                            }
                            break;
                        }
                    }
                } else if is_at_end {
                    if let Some(consonants) = self.consonants_map.get(c_sub) {
                        if !consonants.is_empty() {
                            matched_consonant = true;
                            for p in &paths {
                                for (ci, c_odia) in consonants.iter().take(2).enumerate() {
                                    let mut t1 = p.text.clone();
                                    t1.push_str(c_odia);
                                    next_paths.push(Path {
                                        text: t1,
                                        score: p.score + if ci == 0 { 10 } else { 8 },
                                    });

                                    let mut t2 = p.text.clone();
                                    t2.push_str(c_odia);
                                    t2.push(VIRAMA);
                                    next_paths.push(Path {
                                        text: t2,
                                        score: p.score + if ci == 0 { 6 } else { 4 },
                                    });
                                }
                                if c_sub == "m" {
                                    let mut t3 = p.text.clone();
                                    t3.push_str("\u{0B02}");
                                    next_paths.push(Path {
                                        text: t3,
                                        score: p.score + 5,
                                    });
                                } else if c_sub == "n" {
                                    let mut t3 = p.text.clone();
                                    t3.push_str("\u{0B02}");
                                    next_paths.push(Path {
                                        text: t3,
                                        score: p.score + 5,
                                    });
                                    let mut t4 = p.text.clone();
                                    t4.push_str("\u{0B01}");
                                    next_paths.push(Path {
                                        text: t4,
                                        score: p.score + 4,
                                    });
                                }
                            }
                            i = after_c;
                            break;
                        }
                    }
                } else {
                    // Followed by another consonant -> CONJUNCT FORM
                    // 1. Reph: 'r' followed by consonant (dharma -> ଧର୍ମ)
                    if c_sub == "r" && after_c < len && !is_vowel(bytes[after_c]) {
                        matched_consonant = true;
                        for p in &paths {
                            let mut t = p.text.clone();
                            t.push_str("\u{0B30}\u{0B4D}");
                            next_paths.push(Path {
                                text: t,
                                score: p.score + 12,
                            });
                        }
                        i = after_c;
                        break;
                    }

                    // 2. Check conjuncts_map
                    if let Some(conjuncts) = self.conjuncts_map.get(c_sub) {
                        if !conjuncts.is_empty() {
                            matched_consonant = true;
                            for p in &paths {
                                for (cji, cj_odia) in conjuncts.iter().take(2).enumerate() {
                                    let mut t = p.text.clone();
                                    t.push_str(cj_odia);
                                    next_paths.push(Path {
                                        text: t,
                                        score: p.score + if cji == 0 { 12 } else { 8 },
                                    });
                                }
                            }
                            i = after_c;
                            break;
                        }
                    }

                    // 3. Fallback to primary consonant + virama
                    if let Some(consonants) = self.consonants_map.get(c_sub) {
                        if !consonants.is_empty() {
                            matched_consonant = true;
                            for p in &paths {
                                let mut t = p.text.clone();
                                t.push_str(&consonants[0]);
                                t.push(VIRAMA);
                                next_paths.push(Path {
                                    text: t,
                                    score: p.score + 8,
                                });
                            }
                            i = after_c;
                            break;
                        }
                    }
                }
            }

            if !matched_consonant {
                let fallback_ch = bytes[i] as char;
                for p in &paths {
                    let mut t = p.text.clone();
                    t.push(fallback_ch);
                    next_paths.push(Path {
                        text: t,
                        score: p.score,
                    });
                }
                i += 1;
            }

            // Beam search pruning: keep top 80 paths
            if next_paths.len() > 80 {
                next_paths.sort_by(|a, b| b.score.cmp(&a.score));
                next_paths.truncate(80);
            }

            paths = next_paths;
        }

        let mut results = Vec::new();
        for p in paths {
            if p.text.is_empty() {
                continue;
            }

            let (freq, in_dict) = match dict.has_phonetic_word(&p.text) {
                Some(f) => (f, true),
                None => (1, false),
            };

            let base_score = if in_dict { 200_000 + freq } else { 150_000 } + p.score;
            results.push(Candidate::new(
                p.text,
                base_score,
                0,
                freq,
                if in_dict { "Dict" } else { "Phonetic" },
            ));
        }

        results
    }

    pub fn apply_suffix_rules(&self, input: &str, dict: &Dictionary) -> Vec<Candidate> {
        let mut results = Vec::new();
        if input.len() < 3 {
            return results;
        }

        let lower = input.to_lowercase();

        for (sfx_latin, sfx_odia) in &self.suffixes_rules {
            if lower.len() > sfx_latin.len() + 1 && lower.ends_with(sfx_latin) {
                let root = &lower[..lower.len() - sfx_latin.len()];
                let root_cands = self.generate_syllables(root, dict);
                for rc in root_cands {
                    let mut combined = rc.word;
                    combined.push_str(sfx_odia);
                    results.push(Candidate::new(combined, 140_000, 0, rc.frequency, "Suffix"));
                }
            }
        }

        results
    }
}

