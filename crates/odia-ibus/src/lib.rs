//! C-ABI interface for AR Odia Input Tool IBus engine.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::path::PathBuf;
use std::sync::Mutex;

use odia_core::{TransliterationOptions, Transliterator};

static EMBEDDED_BUNDLE: &[u8] = include_bytes!("../../../data/odia_bundle.bin");

pub struct EngineHandle {
    transliterator: Mutex<Transliterator>,
}

#[no_mangle]
pub extern "C" fn odia_engine_new(bundle_path_ptr: *const c_char) -> *mut EngineHandle {
    let mut trans = Transliterator::new();
    let mut initialized = false;

    if !bundle_path_ptr.is_null() {
        if let Ok(c_str) = unsafe { CStr::from_ptr(bundle_path_ptr) }.to_str() {
            let path = PathBuf::from(c_str);
            if path.exists() && trans.initialize(&path) {
                initialized = true;
            }
        }
    }

    if !initialized {
        let candidates = [
            PathBuf::from("/usr/share/ar-odia/odia_bundle.bin"),
            PathBuf::from("/usr/local/share/ar-odia/odia_bundle.bin"),
            PathBuf::from("data/odia_bundle.bin"),
        ];
        for c in &candidates {
            if c.exists() && trans.initialize(c) {
                initialized = true;
                break;
            }
        }
    }

    if !initialized {
        let _ = trans.initialize_from_bytes(EMBEDDED_BUNDLE);
    }

    Box::into_raw(Box::new(EngineHandle {
        transliterator: Mutex::new(trans),
    }))
}

#[no_mangle]
pub extern "C" fn odia_engine_transliterate(
    handle_ptr: *mut EngineHandle,
    word_ptr: *const c_char,
    out_buf: *mut c_char,
    max_len: usize,
) -> i32 {
    if handle_ptr.is_null() || word_ptr.is_null() || out_buf.is_null() || max_len < 2 {
        return -1;
    }

    let word = match unsafe { CStr::from_ptr(word_ptr) }.to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    let handle = unsafe { &*handle_ptr };
    let trans = match handle.transliterator.lock() {
        Ok(guard) => guard,
        Err(_) => return -1,
    };

    let opts = TransliterationOptions {
        max_candidates: 9,
        convert_period_to_danda: true,
        allow_capital_hints: true,
        prefer_odia_numerals: false,
    };

    let candidates = trans.transliterate(word, &opts);
    let words: Vec<String> = candidates.into_iter().map(|c| c.word).collect();

    let joined = words.join("\t");
    let c_res = match CString::new(joined) {
        Ok(s) => s,
        Err(_) => return -1,
    };

    let bytes = c_res.as_bytes_with_nul();
    if bytes.len() > max_len {
        return -2;
    }

    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr() as *const c_char, out_buf, bytes.len());
    }

    words.len() as i32
}

#[no_mangle]
pub extern "C" fn odia_engine_record_choice(
    handle_ptr: *mut EngineHandle,
    input_ptr: *const c_char,
    chosen_ptr: *const c_char,
) {
    if handle_ptr.is_null() || input_ptr.is_null() || chosen_ptr.is_null() {
        return;
    }

    let input = match unsafe { CStr::from_ptr(input_ptr) }.to_str() {
        Ok(s) => s,
        Err(_) => return,
    };
    let chosen = match unsafe { CStr::from_ptr(chosen_ptr) }.to_str() {
        Ok(s) => s,
        Err(_) => return,
    };

    let handle = unsafe { &*handle_ptr };
    if let Ok(mut trans) = handle.transliterator.lock() {
        trans.record_user_choice(input, chosen);
    }
}

#[no_mangle]
pub extern "C" fn odia_engine_clear_session(handle_ptr: *mut EngineHandle) {
    if handle_ptr.is_null() {
        return;
    }
    let handle = unsafe { &*handle_ptr };
    if let Ok(mut trans) = handle.transliterator.lock() {
        trans.clear_session();
    }
}

#[no_mangle]
pub extern "C" fn odia_engine_free(handle_ptr: *mut EngineHandle) {
    if !handle_ptr.is_null() {
        unsafe {
            drop(Box::from_raw(handle_ptr));
        }
    }
}
