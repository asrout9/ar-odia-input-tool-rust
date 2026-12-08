use windows_core::GUID;

/// CLSID for AR Odia Input Tool Text Service: {8E8170D1-1C2F-4A9F-9C4B-4DC0D88AE52B}
pub const CLSID_AR_ODIA_TEXT_SERVICE: GUID = GUID::from_u128(0x8e8170d1_1c2f_4a9f_9c4b_4dc0d88ae52b);

/// Language Profile GUID for Odia: {8E8170D2-1C2F-4A9F-9C4B-4DC0D88AE52B}
pub const GUID_AR_ODIA_PROFILE: GUID = GUID::from_u128(0x8e8170d2_1c2f_4a9f_9c4b_4dc0d88ae52b);

pub const CLSID_STRING: &str = "{8E8170D1-1C2F-4A9F-9C4B-4DC0D88AE52B}";
pub const SERVICE_NAME: &str = "AR Odia Input Tool";
pub const ODIA_LANGID: u16 = 0x0448; // Oriya / Odia

pub const DANDA: char = '\u{0964}';
pub const DOUBLE_DANDA: char = '\u{0965}';

/// Converts a Rust `&str` to UTF-16 without null terminator.
pub fn to_utf16(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// Converts a Rust `&str` to null-terminated UTF-16 (`PCWSTR` compatible).
pub fn to_utf16_z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

