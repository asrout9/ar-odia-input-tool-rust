//! Core types and constants for Odia script transliteration.

// Unicode Constants
pub const ODIA_BASE: char = '\u{0B00}';
pub const VIRAMA: char = '\u{0B4D}'; // Halant (୍)
pub const ANUSVARA: char = '\u{0B02}'; // ଂ
pub const VISARGA: char = '\u{0B03}'; // ଃ
pub const CANDRABINDU: char = '\u{0B01}'; // ଁ
pub const DANDA: char = '\u{0964}'; // Odia full stop (।)
pub const DOUBLE_DANDA: char = '\u{0965}'; // Double Danda (॥)
pub const ZWJ: char = '\u{200D}'; // Zero Width Joiner
pub const ZWNJ: char = '\u{200C}'; // Zero Width Non-Joiner
pub const ODIA_DIGIT_ZERO: u32 = 0x0B66; // ୦

/// A candidate transliteration option produced by the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub word: String,
    pub score: i32,
    pub edit_distance: i32,
    pub frequency: i32,
    pub tag: String,
}

impl Candidate {
    pub fn new(word: impl Into<String>, score: i32, edit_distance: i32, frequency: i32, tag: impl Into<String>) -> Self {
        Self {
            word: word.into(),
            score,
            edit_distance,
            frequency,
            tag: tag.into(),
        }
    }
}

/// Configuration options for the transliteration pipeline.
#[derive(Debug, Clone)]
pub struct TransliterationOptions {
    pub max_candidates: usize,
    pub convert_period_to_danda: bool,
    pub allow_capital_hints: bool,
    pub prefer_odia_numerals: bool,
}

impl Default for TransliterationOptions {
    fn default() -> Self {
        Self {
            max_candidates: 30,
            convert_period_to_danda: true,
            allow_capital_hints: true,
            prefer_odia_numerals: false,
        }
    }
}

