//! Adaptive session cache for learning user preferences and custom overrides.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SessionCache {
    overrides: HashMap<String, String>,
    prefer_odia_numerals: bool,
}

impl Default for SessionCache {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionCache {
    pub fn new() -> Self {
        Self {
            overrides: HashMap::new(),
            prefer_odia_numerals: false,
        }
    }

    pub fn record_selection(&mut self, input: &str, selected_word: &str) {
        self.overrides.insert(input.to_string(), selected_word.to_string());
    }

    pub fn try_get_override(&self, input: &str) -> Option<&String> {
        self.overrides.get(input)
    }

    pub fn set_prefer_odia_numerals(&mut self, prefer: bool) {
        self.prefer_odia_numerals = prefer;
    }

    pub fn get_prefer_odia_numerals(&self) -> bool {
        self.prefer_odia_numerals
    }

    pub fn clear(&mut self) {
        self.overrides.clear();
        self.prefer_odia_numerals = false;
    }
}

