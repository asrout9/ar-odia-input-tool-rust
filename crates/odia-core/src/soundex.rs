//! Soundex phonetic key algorithm for Odia transliteration.

use regex::Regex;
use std::sync::OnceLock;

static RE_NON_AZ: OnceLock<Regex> = OnceLock::new();
static RE_C_EI: OnceLock<Regex> = OnceLock::new();
static RE_ASPIRATES: OnceLock<Regex> = OnceLock::new();
static RE_Y_NON_VOWEL: OnceLock<Regex> = OnceLock::new();
static RE_NON_VOWEL_Y_END: OnceLock<Regex> = OnceLock::new();
static RE_IY_VOWEL: OnceLock<Regex> = OnceLock::new();
static RE_AOY_IE: OnceLock<Regex> = OnceLock::new();
static RE_VOWELS: OnceLock<Regex> = OnceLock::new();

pub struct Soundex;

impl Soundex {
    pub fn replace_consonant_clusters(input: &str) -> String {
        let mut s = input.replace('x', "ks");
        let re_c_ei = RE_C_EI.get_or_init(|| Regex::new(r"c([ei])").unwrap());
        s = re_c_ei.replace_all(&s, "s$1").to_string();
        s = s.replace("ch", "Ch");
        s = s.replace("cC", "CC");
        s = s.replace('c', "k");
        s = s.replace('C', "c");
        s = s.replace('q', "k");
        s = s.replace('z', "j");
        s = s.replace('f', "ph");
        s = s.replace("ow", "ou");
        s = s.replace('w', "v");
        s
    }

    pub fn remove_vowels_and_aspirates(input: &str) -> String {
        let re_asp = RE_ASPIRATES.get_or_init(|| Regex::new(r"([bcdgjkpst])h+").unwrap());
        let mut s = re_asp.replace_all(input, "$1").to_string();

        let re_y_nv = RE_Y_NON_VOWEL.get_or_init(|| Regex::new(r"y([^aeiou])").unwrap());
        s = re_y_nv.replace_all(&s, "$1").to_string();

        let re_nv_y = RE_NON_VOWEL_Y_END.get_or_init(|| Regex::new(r"([^aeiou])y$").unwrap());
        s = re_nv_y.replace_all(&s, "$1").to_string();

        let re_iy = RE_IY_VOWEL.get_or_init(|| Regex::new(r"iy([aeou])").unwrap());
        s = re_iy.replace_all(&s, "i$1").to_string();

        let re_aoy = RE_AOY_IE.get_or_init(|| Regex::new(r"([ao])y(i|e+)").unwrap());
        s = re_aoy.replace_all(&s, "$1$2").to_string();

        let re_vow = RE_VOWELS.get_or_init(|| Regex::new(r"[aeiou]").unwrap());
        s = re_vow.replace_all(&s, "").to_string();

        s
    }

    pub fn deduplicate_consecutive(input: &str) -> String {
        if input.is_empty() {
            return String::new();
        }
        let mut result = String::with_capacity(input.len());
        let mut prev = None;
        for c in input.chars() {
            if Some(c) != prev {
                result.push(c);
                prev = Some(c);
            }
        }
        result
    }

    pub fn compute_key(input: &str) -> String {
        if input.is_empty() {
            return String::new();
        }
        let lower = input.to_lowercase();
        let re_non_az = RE_NON_AZ.get_or_init(|| Regex::new(r"[^a-z!]").unwrap());
        let mut s = re_non_az.replace_all(&lower, "").to_string();
        if s.is_empty() {
            return String::new();
        }

        s = Self::replace_consonant_clusters(&s);
        let first_char = match s.chars().next() {
            Some(c) => c,
            None => return String::new(),
        };

        s = Self::deduplicate_consecutive(&s);
        s = Self::remove_vowels_and_aspirates(&s);
        s = Self::deduplicate_consecutive(&s);

        if s.is_empty() || s.chars().next() != Some(first_char) {
            s.insert(0, first_char);
        }
        s
    }

    pub fn compute_candidate_keys(input: &str) -> Vec<String> {
        let mut keys = Vec::new();
        let primary = Self::compute_key(input);
        if !primary.is_empty() {
            keys.push(primary);
        }

        let lower = input.to_lowercase();

        // 1. gy <-> jn / jny
        if lower.contains("gy") {
            let s_jn = lower.replace("gy", "jn");
            let k = Self::compute_key(&s_jn);
            if !k.is_empty() && !keys.contains(&k) {
                keys.push(k);
            }

            let s_jny = lower.replace("gy", "jny");
            let k = Self::compute_key(&s_jny);
            if !k.is_empty() && !keys.contains(&k) {
                keys.push(k);
            }
        }

        // 2. Nasalization before sibilants (e.g. jigyansa -> jigyasa)
        if lower.contains("ns") || lower.contains("nsh") {
            let s_clean = lower.replace("ns", "s");
            let k = Self::compute_key(&s_clean);
            if !k.is_empty() && !keys.contains(&k) {
                keys.push(k);
            }

            if s_clean.contains("gy") {
                let s_gy = s_clean.replace("gy", "jn");
                let k = Self::compute_key(&s_gy);
                if !k.is_empty() && !keys.contains(&k) {
                    keys.push(k);
                }
            }
        }

        // 3. w <-> v <-> b
        if lower.contains('w') || lower.contains('v') {
            let s_b: String = lower
                .chars()
                .map(|c| if c == 'w' || c == 'v' { 'b' } else { c })
                .collect();
            let k = Self::compute_key(&s_b);
            if !k.is_empty() && !keys.contains(&k) {
                keys.push(k);
            }
        }

        // 4. Sibilant interchange: s <-> sh
        if lower.contains("sh") {
            let s_s = lower.replace("sh", "s");
            let k = Self::compute_key(&s_s);
            if !k.is_empty() && !keys.contains(&k) {
                keys.push(k);
            }
        } else if lower.contains('s') {
            let s_sh = lower.replace('s', "sh");
            let k = Self::compute_key(&s_sh);
            if !k.is_empty() && !keys.contains(&k) {
                keys.push(k);
            }
        }

        // 5. Initial vowel prefix variation
        if !lower.is_empty() && (lower.starts_with('a') || lower.starts_with('u')) {
            let k_no_vowel = Self::compute_key(&lower[1..]);
            if !k_no_vowel.is_empty() && !keys.contains(&k_no_vowel) {
                keys.push(k_no_vowel);
            }
        } else if !lower.is_empty() && !lower.starts_with('a') {
            let k_a = Self::compute_key(&format!("a{}", lower));
            if !k_a.is_empty() && !keys.contains(&k_a) {
                keys.push(k_a);
            }
        }

        keys
    }
}

