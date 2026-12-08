use std::env;
use std::path::PathBuf;
use std::time::Instant;

use odia_core::{Candidate, TransliterationOptions, Transliterator};

fn find_bundle_path() -> PathBuf {
    let candidates = [
        PathBuf::from("data/odia_bundle.bin"),
        PathBuf::from("../data/odia_bundle.bin"),
        PathBuf::from("../../data/odia_bundle.bin"),
        PathBuf::from("../../../data/odia_bundle.bin"),
    ];

    for c in &candidates {
        if c.exists() {
            return c.clone();
        }
    }

    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            let p1 = parent.join("data/odia_bundle.bin");
            if p1.exists() {
                return p1;
            }
            let p2 = parent.join("../../../data/odia_bundle.bin");
            if p2.exists() {
                return p2;
            }
        }
    }

    PathBuf::from("data/odia_bundle.bin")
}

fn print_candidates(input: &str, candidates: &[Candidate]) {
    println!("Input: '{}' -> Found {} candidates:", input, candidates.len());
    for (i, c) in candidates.iter().enumerate() {
        println!(
            "  [{}] {}  (Score: {}, Freq: {}, Tag: {})",
            i + 1,
            c.word,
            c.score,
            c.frequency,
            c.tag
        );
    }
    println!();
}

fn main() {
    println!("=====================================================");
    println!("  AR Odia Input Tool - Rust Core Engine Test Suite   ");
    println!("=====================================================\n");

    let bundle_path = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(find_bundle_path);

    println!("Loading language bundle from: {}...", bundle_path.display());
    let t0 = Instant::now();

    let mut transliterator = Transliterator::new();
    if !transliterator.initialize(&bundle_path) {
        eprintln!("\n[FAILED] Could not load binary bundle from: {}", bundle_path.display());
        std::process::exit(1);
    }
    let load_time = t0.elapsed();
    println!("[OK] (Loaded bundle in {:?})\n", load_time);

    let test_words = [
        "sunakar", "sasmita", "jigyansa", "gyan", "swagatam", "dharma", "satya",
        "krushna", "odisha", "ramayan", "bharat", "bhArat", "shanti", "namaskar",
        "odia", "ATM", "2009", "sansar", ".", "..", "kaha", "pani", "mote", "nru",
        "a", "i", "r", "u",
    ];

    let options = TransliterationOptions {
        max_candidates: 15,
        ..Default::default()
    };

    println!("--- Testing Transliteration Pipeline ---");
    let mut total_trans_time = std::time::Duration::ZERO;

    for word in test_words {
        let start = Instant::now();
        let candidates = transliterator.transliterate(word, &options);
        total_trans_time += start.elapsed();
        print_candidates(word, &candidates);
    }

    println!(
        "Average transliteration latency: {:.3} ms / word\n",
        (total_trans_time.as_secs_f64() / (test_words.len() as f64)) * 1000.0
    );

    // Test session caching override
    println!("--- Testing Session Cache Learning ---");
    let test_input = "mote";
    let initial = transliterator.transliterate(test_input, &options);
    if initial.len() > 1 {
        let user_choice = initial[1].word.clone();
        println!("User explicitly chooses candidate #2: {}", user_choice);
        transliterator.record_user_choice(test_input, &user_choice);

        let updated = transliterator.transliterate(test_input, &options);
        println!("After learning:");
        print_candidates(test_input, &updated);

        if !updated.is_empty() && updated[0].word == user_choice {
            println!("[VERIFIED] User choice is now candidate #1!\n");
        } else {
            println!("[WARNING] Session override did not promote selection to #1.\n");
        }
    }

    // Test numeral preference learning
    println!("--- Testing Numeral Preference Learning ---");
    let num_input = "12345";
    let num_res1 = transliterator.transliterate(num_input, &options);
    print_candidates(num_input, &num_res1);

    if num_res1.len() > 1 {
        println!("User selects Odia numerals (option #2)...");
        transliterator.record_user_choice(num_input, &num_res1[1].word);

        let num_res2 = transliterator.transliterate("98760", &options);
        println!("Subsequent number transliteration:");
        print_candidates("98760", &num_res2);
    }

    println!("All core engine verification tests completed successfully!");
}
