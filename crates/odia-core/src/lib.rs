//! # Odia Core
//!
//! A fast, accurate, zero-external-dependency transliteration core for the Odia language.

pub mod bundle;
pub mod cache;
pub mod dictionary;
pub mod edit_distance;
pub mod soundex;
pub mod syllable;
pub mod transliterator;
pub mod types;

pub use bundle::BundleReader;
pub use cache::SessionCache;
pub use dictionary::Dictionary;
pub use edit_distance::EditDistance;
pub use soundex::Soundex;
pub use transliterator::Transliterator;
pub use types::{Candidate, TransliterationOptions};

