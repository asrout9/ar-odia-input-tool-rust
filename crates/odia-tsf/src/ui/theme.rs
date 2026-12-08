use std::ffi::c_void;
use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    CreateFontW, GetDC, GetDeviceCaps, ReleaseDC, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS,
    DEFAULT_CHARSET, DEFAULT_PITCH, FF_DONTCARE, FW_BOLD, FW_NORMAL, FW_SEMIBOLD, HFONT,
    LOGPIXELSY, OUT_DEFAULT_PRECIS,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, REG_VALUE_TYPE,
};
use windows_core::PCWSTR;

use crate::constants::to_utf16_z;

pub const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

#[derive(Debug, Clone, Copy)]
pub struct ThemeColors {
    pub bg: COLORREF,
    pub bg_surface: COLORREF,
    pub bg_selected: COLORREF,
    pub text_primary: COLORREF,
    pub text_secondary: COLORREF,
    pub text_selected: COLORREF,
    pub accent: COLORREF,
    pub badge_bg: COLORREF,
    pub badge_text: COLORREF,
    pub border: COLORREF,
}

pub fn is_dark_theme() -> bool {
    let subkey = to_utf16_z("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let value_name = to_utf16_z("AppsUseLightTheme");
    let mut hkey = HKEY::default();
    let mut value: u32 = 1;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    let mut ty = REG_VALUE_TYPE::default();

    unsafe {
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            Some(0),
            KEY_READ,
            &mut hkey,
        )
        .is_ok()
        {
            let _ = RegQueryValueExW(
                hkey,
                PCWSTR(value_name.as_ptr()),
                None,
                Some(&mut ty),
                Some(&mut value as *mut u32 as *mut u8),
                Some(&mut size),
            );
            let _ = RegCloseKey(hkey);
        }
    }

    value == 0
}

pub fn get_colors(dark_mode: bool) -> ThemeColors {
    if dark_mode {
        ThemeColors {
            bg: rgb(32, 32, 32),
            bg_surface: rgb(45, 45, 45),
            bg_selected: rgb(22, 101, 52),
            text_primary: rgb(255, 255, 255),
            text_secondary: rgb(160, 160, 160),
            text_selected: rgb(240, 253, 244),
            accent: rgb(74, 222, 128),
            badge_bg: rgb(55, 55, 55),
            badge_text: rgb(200, 200, 200),
            border: rgb(70, 70, 70),
        }
    } else {
        ThemeColors {
            bg: rgb(248, 249, 250),
            bg_surface: rgb(255, 255, 255),
            bg_selected: rgb(22, 101, 52),
            text_primary: rgb(20, 20, 20),
            text_secondary: rgb(100, 100, 100),
            text_selected: rgb(255, 255, 255),
            accent: rgb(22, 101, 52),
            badge_bg: rgb(230, 230, 230),
            badge_text: rgb(70, 70, 70),
            border: rgb(218, 220, 224),
        }
    }
}

pub fn create_font(face: &str, point_size: i32, weight: i32) -> HFONT {
    let face_w = to_utf16_z(face);
    unsafe {
        let hdc = GetDC(None);
        let log_pixels_y = GetDeviceCaps(Some(hdc), LOGPIXELSY);
        ReleaseDC(None, hdc);

        let height = -((point_size * log_pixels_y + 36) / 72);
        CreateFontW(
            height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            PCWSTR(face_w.as_ptr()),
        )
    }
}

pub fn create_odia_font(point_size: i32, bold: bool) -> HFONT {
    create_font(
        "Nirmala UI",
        point_size,
        if bold { FW_BOLD.0 as i32 } else { FW_NORMAL.0 as i32 },
    )
}

pub fn create_badge_font(point_size: i32) -> HFONT {
    create_font("Segoe UI", point_size, FW_SEMIBOLD.0 as i32)
}

pub fn apply_window_rounding(hwnd: HWND) {
    let preference = DWMWCP_ROUND;
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &preference as *const _ as *const c_void,
            std::mem::size_of_val(&preference) as u32,
        );
    }
}

