#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;

use odia_core::{Candidate, TransliterationOptions, Transliterator};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct CandidateDto {
    word: String,
    score: i32,
    frequency: i32,
    tag: String,
}

impl From<Candidate> for CandidateDto {
    fn from(c: Candidate) -> Self {
        Self {
            word: c.word,
            score: c.score,
            frequency: c.frequency,
            tag: c.tag,
        }
    }
}

struct AppState {
    transliterator: Mutex<Transliterator>,
}

fn find_bundle_path() -> PathBuf {
    let candidates = [
        PathBuf::from("data/odia_bundle.bin"),
        PathBuf::from("../data/odia_bundle.bin"),
        PathBuf::from("../../data/odia_bundle.bin"),
        PathBuf::from("../../../data/odia_bundle.bin"),
        PathBuf::from("/usr/share/ar-odia/odia_bundle.bin"),
        PathBuf::from("/usr/local/share/ar-odia/odia_bundle.bin"),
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

#[tauri::command]
fn transliterate(state: State<AppState>, input: String) -> Vec<CandidateDto> {
    let trans = state.transliterator.lock().unwrap();
    let options = TransliterationOptions {
        max_candidates: 15,
        ..Default::default()
    };
    trans
        .transliterate(&input, &options)
        .into_iter()
        .map(CandidateDto::from)
        .collect()
}

#[tauri::command]
fn record_choice(state: State<AppState>, input: String, chosen: String) {
    let mut trans = state.transliterator.lock().unwrap();
    trans.record_user_choice(&input, &chosen);
}

#[tauri::command]
fn clear_session(state: State<AppState>) {
    let mut trans = state.transliterator.lock().unwrap();
    trans.clear_session();
}

static EMBEDDED_BUNDLE: &[u8] = include_bytes!("../../../data/odia_bundle.bin");

fn main() {
    let bundle_path = find_bundle_path();
    let mut transliterator = Transliterator::new();

    if bundle_path.exists() && transliterator.initialize(&bundle_path) {
        println!("Loaded language bundle from: {}", bundle_path.display());
    } else if transliterator.initialize_from_bytes(EMBEDDED_BUNDLE) {
        println!("Loaded embedded language bundle ({} bytes)", EMBEDDED_BUNDLE.len());
    } else {
        eprintln!("[ERROR] Failed to initialize transliterator bundle!");
    }

    let state = AppState {
        transliterator: Mutex::new(transliterator),
    };

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            transliterate,
            record_choice,
            clear_session
        ])
        .run(tauri::generate_context!())
        .expect("error while running AR Odia Input Tool application");
}
