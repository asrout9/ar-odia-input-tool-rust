use std::cell::RefCell;
use std::rc::Rc;

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreatePen, CreateSolidBrush,
    DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, InvalidateRect, PtInRect, RoundRect,
    SelectObject, SetBkMode, SetTextColor, DT_CENTER, DT_SINGLELINE, DT_VCENTER, HBITMAP, HDC,
    HFONT, PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};

const WM_MOUSELEAVE: u32 = 0x02A3;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, GetWindowLongPtrW,
    IsWindowVisible, LoadCursorW, RegisterClassExW, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW,
    SWP_NOACTIVATE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE, SW_SHOWNOACTIVATE, WM_ERASEBKGND,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_NCCREATE, WM_NCDESTROY,
    WM_PAINT, WM_SIZE, WNDCLASSEXW, WS_CAPTION, WS_CLIPSIBLINGS, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_SYSMENU,
};
use windows_core::PCWSTR;

use super::theme::{apply_window_rounding, create_badge_font, create_odia_font, get_colors, is_dark_theme};
use crate::constants::{to_utf16, to_utf16_z};

struct VisualKey {
    token: &'static str,
    display_char: &'static str,
    insert_char: &'static str,
    colspan: i32,
    rect: RECT,
}

impl VisualKey {
    const fn new(
        token: &'static str,
        display_char: &'static str,
        insert_char: &'static str,
        colspan: i32,
    ) -> Self {
        Self {
            token,
            display_char,
            insert_char,
            colspan,
            rect: RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
        }
    }
}

struct KeyboardInner {
    hwnd: Option<HWND>,
    rows: Vec<Vec<VisualKey>>,
    hovered: Option<(usize, usize)>,
    pressed: Option<(usize, usize)>,
    odia_font: HFONT,
    label_font: HFONT,
    on_key_inserted: Option<Rc<dyn Fn(&str)>>,
}

impl Default for KeyboardInner {
    fn default() -> Self {
        Self {
            hwnd: None,
            rows: build_rows(),
            hovered: None,
            pressed: None,
            odia_font: HFONT::default(),
            label_font: HFONT::default(),
            on_key_inserted: None,
        }
    }
}

fn build_rows() -> Vec<Vec<VisualKey>> {
    let k = VisualKey::new;
    vec![
        vec![
            k("a", "ଅ", "\u{0B05}", 1),
            k("aa", "ଆ", "\u{0B06}", 1),
            k("i", "ଇ", "\u{0B07}", 1),
            k("ii", "ଈ", "\u{0B08}", 1),
            k("u", "ଉ", "\u{0B09}", 1),
            k("uu", "ଊ", "\u{0B0A}", 1),
            k("vocalicr", "ଋ", "\u{0B0B}", 1),
            k("e", "ଏ", "\u{0B0F}", 1),
            k("ai", "ଐ", "\u{0B10}", 1),
            k("o", "ଓ", "\u{0B13}", 1),
            k("au", "ଔ", "\u{0B14}", 1),
        ],
        vec![
            k("ka", "କ", "\u{0B15}", 1),
            k("kha", "ଖ", "\u{0B16}", 1),
            k("ga", "ଗ", "\u{0B17}", 1),
            k("gha", "ଘ", "\u{0B18}", 1),
            k("nga", "ଙ", "\u{0B19}", 1),
            k("blank", "", "", 1),
            k("pa", "ପ", "\u{0B2A}", 1),
            k("pha", "ଫ", "\u{0B2B}", 1),
            k("ba", "ବ", "\u{0B2C}", 1),
            k("bha", "ଭ", "\u{0B2D}", 1),
            k("ma", "ମ", "\u{0B2E}", 1),
        ],
        vec![
            k("virama", "◌୍", "\u{0B4D}", 1),
            k("signaa", "◌ା", "\u{0B3E}", 1),
            k("signi", "◌ି", "\u{0B3F}", 1),
            k("signii", "◌ୀ", "\u{0B40}", 1),
            k("signu", "◌ୁ", "\u{0B41}", 1),
            k("signuu", "◌ୂ", "\u{0B42}", 1),
            k("signvocalicr", "◌ୃ", "\u{0B43}", 1),
            k("signe", "◌େ", "\u{0B47}", 1),
            k("signai", "◌ୈ", "\u{0B48}", 1),
            k("signo", "◌ୋ", "\u{0B4B}", 1),
            k("signau", "◌ୌ", "\u{0B4C}", 1),
        ],
        vec![
            k("ca", "ଚ", "\u{0B1A}", 1),
            k("cha", "ଛ", "\u{0B1B}", 1),
            k("ja", "ଜ", "\u{0B1C}", 1),
            k("jha", "ଝ", "\u{0B1D}", 1),
            k("nya", "ଞ", "\u{0B1E}", 1),
            k("blank", "", "", 1),
            k("ya", "ଯ", "\u{0B2F}", 1),
            k("ra", "ର", "\u{0B30}", 1),
            k("lla", "ଳ", "\u{0B33}", 1),
            k("sha", "ଶ", "\u{0B36}", 1),
            k("ssa", "ଷ", "\u{0B37}", 1),
        ],
        vec![
            k("tta", "ଟ", "\u{0B1F}", 1),
            k("ttha", "ଠ", "\u{0B20}", 1),
            k("dda", "ଡ", "\u{0B21}", 1),
            k("ddha", "ଢ", "\u{0B22}", 1),
            k("nna", "ଣ", "\u{0B23}", 1),
            k("blank", "", "", 1),
            k("sa", "ସ", "\u{0B38}", 1),
            k("ha", "ହ", "\u{0B39}", 1),
            k("kssa", "କ୍ଷ", "\u{0B15}\u{0B4D}\u{0B37}", 1),
            k("yya", "ୟ", "\u{0B5F}", 1),
            k("la", "ଲ", "\u{0B32}", 1),
        ],
        vec![
            k("virama", "◌୍", "\u{0B4D}", 1),
            k("signaa", "◌ା", "\u{0B3E}", 1),
            k("signi", "◌ି", "\u{0B3F}", 1),
            k("signii", "◌ୀ", "\u{0B40}", 1),
            k("signu", "◌ୁ", "\u{0B41}", 1),
            k("signuu", "◌ୂ", "\u{0B42}", 1),
            k("signvocalicr", "◌ୃ", "\u{0B43}", 1),
            k("signe", "◌େ", "\u{0B47}", 1),
            k("signai", "◌ୈ", "\u{0B48}", 1),
            k("signo", "◌ୋ", "\u{0B4B}", 1),
            k("signau", "◌ୌ", "\u{0B4C}", 1),
        ],
        vec![
            k("ta", "ତ", "\u{0B24}", 1),
            k("tha", "ଥ", "\u{0B25}", 1),
            k("da", "ଦ", "\u{0B26}", 1),
            k("dha", "ଧ", "\u{0B27}", 1),
            k("na", "ନ", "\u{0B28}", 1),
            k("blank", "", "", 1),
            k("blank", "", "", 1),
            k("dddha", "ଡ଼", "\u{0B5C}", 1),
            k("rha", "ଢ଼", "\u{0B5D}", 1),
            k("va", "ୱ", "\u{0B35}", 1),
            k("oriyawa", "୰", "\u{0B71}", 1),
        ],
        vec![
            k("candrabindu", "◌ଁ", "\u{0B01}", 1),
            k("anusvara", "◌ଂ", "\u{0B02}", 1),
            k("visarga", "◌ଃ", "\u{0B03}", 1),
            k("space", "Done", "", 5),
            k("blank", "", "", 1),
            k("oriyaisshar", "୰", "\u{0B70}", 1),
            k("shrii", "ଶ୍ରୀ", "\u{0B36}\u{0B4D}\u{0B30}\u{0B40}", 1),
        ],
    ]
}

pub struct VisualKeyboardWindow {
    inner: Rc<RefCell<KeyboardInner>>,
}

impl Default for VisualKeyboardWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for VisualKeyboardWindow {
    fn drop(&mut self) {
        self.destroy();
    }
}

impl VisualKeyboardWindow {
    pub fn new() -> Self {
        Self {
            inner: Rc::new(RefCell::new(KeyboardInner::default())),
        }
    }

    pub fn create(&self, hinstance: HINSTANCE, parent: Option<HWND>) -> bool {
        let class_name = to_utf16_z("AR_Odia_Visual_Keyboard");
        let title = to_utf16_z("AR Odia Visual Keyboard");

        unsafe {
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wnd_proc),
                hInstance: hinstance,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            RegisterClassExW(&wc);

            let raw = Rc::into_raw(self.inner.clone());
            let hwnd_res = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                PCWSTR(class_name.as_ptr()),
                PCWSTR(title.as_ptr()),
                WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_CLIPSIBLINGS,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                470,
                360,
                parent,
                None,
                Some(hinstance),
                Some(raw as *const _),
            );

            let Ok(hwnd) = hwnd_res else {
                drop(Rc::from_raw(raw));
                return false;
            };

            apply_window_rounding(hwnd);

            let mut state = self.inner.borrow_mut();
            state.hwnd = Some(hwnd);
            state.odia_font = create_odia_font(12, false);
            state.label_font = create_badge_font(10);
            recalculate_key_positions(&mut state);
            true
        }
    }

    pub fn destroy(&self) {
        let hwnd = {
            let mut state = self.inner.borrow_mut();
            let h = state.hwnd.take();
            unsafe {
                if !state.odia_font.0.is_null() {
                    let _ = DeleteObject(state.odia_font.into());
                    state.odia_font = HFONT::default();
                }
                if !state.label_font.0.is_null() {
                    let _ = DeleteObject(state.label_font.into());
                    state.label_font = HFONT::default();
                }
            }
            h
        };
        if let Some(h) = hwnd {
            unsafe {
                let _ = DestroyWindow(h);
            }
        }
    }

    pub fn set_on_key_inserted<F>(&self, cb: F)
    where
        F: Fn(&str) + 'static,
    {
        self.inner.borrow_mut().on_key_inserted = Some(Rc::new(cb));
    }

    pub fn toggle(&self, x: i32, y: i32) {
        let hwnd = self.inner.borrow().hwnd;
        let Some(h) = hwnd else {
            return;
        };
        unsafe {
            if IsWindowVisible(h).as_bool() {
                let _ = ShowWindow(h, SW_HIDE);
            } else if x >= 0 && y >= 0 {
                let _ = SetWindowPos(
                    h,
                    Some(HWND_TOPMOST),
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            } else {
                let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
            }
        }
    }
}

fn recalculate_key_positions(state: &mut KeyboardInner) {
    let Some(hwnd) = state.hwnd else {
        return;
    };
    let mut client = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut client);
    }

    let margin_x = 10;
    let margin_y = 10;
    let gap = 4;
    let cols = 11;
    let rows_count = state.rows.len() as i32;
    if rows_count == 0 {
        return;
    }

    let avail_w = (client.right - client.left) - margin_x * 2 - gap * (cols - 1);
    let key_w = avail_w / cols;
    let avail_h = (client.bottom - client.top) - margin_y * 2 - gap * (rows_count - 1);
    let key_h = avail_h / rows_count;

    for (r, row) in state.rows.iter_mut().enumerate() {
        let mut current_x = margin_x;
        let current_y = margin_y + (r as i32) * (key_h + gap);
        for k in row.iter_mut() {
            let w = k.colspan * key_w + (k.colspan - 1) * gap;
            k.rect = RECT {
                left: current_x,
                top: current_y,
                right: current_x + w,
                bottom: current_y + key_h,
            };
            current_x += w + gap;
        }
    }
}

fn loword(l: usize) -> i32 {
    (l & 0xFFFF) as i16 as i32
}

fn hiword(l: usize) -> i32 {
    ((l >> 16) & 0xFFFF) as i16 as i32
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = &*(lparam.0 as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as _);
        return LRESULT(1);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<KeyboardInner>;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    if msg == WM_NCDESTROY {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        drop(Rc::from_raw(ptr));
        return LRESULT(0);
    }

    let rc = Rc::from_raw(ptr);
    let rc_keep = rc.clone();
    std::mem::forget(rc_keep);

    let result = match msg {
        WM_SIZE => {
            recalculate_key_positions(&mut rc.borrow_mut());
            let _ = InvalidateRect(Some(hwnd), None, false);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            paint(&rc.borrow(), hwnd, hdc);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let pt = POINT {
                x: loword(lparam.0 as usize),
                y: hiword(lparam.0 as usize),
            };
            {
                let mut state = rc.borrow_mut();
                let old = state.hovered;
                state.hovered = state.rows.iter().enumerate().find_map(|(r, row)| {
                    row.iter()
                        .position(|k| PtInRect(&k.rect, pt).as_bool())
                        .map(|c| (r, c))
                });
                if state.hovered != old {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
            }
            let mut tme = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            let _ = TrackMouseEvent(&mut tme);
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            rc.borrow_mut().hovered = None;
            let _ = InvalidateRect(Some(hwnd), None, false);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let pt = POINT {
                x: loword(lparam.0 as usize),
                y: hiword(lparam.0 as usize),
            };
            let mut action: Option<(Option<Rc<dyn Fn(&str)>>, &'static str, bool)> = None;
            {
                let mut state = rc.borrow_mut();
                'outer: for (r, row) in state.rows.iter().enumerate() {
                    for (c, k) in row.iter().enumerate() {
                        if PtInRect(&k.rect, pt).as_bool() {
                            if k.token == "blank" {
                                break 'outer;
                            }
                            let is_done = k.token == "space" && k.display_char == "Done";
                            let cb = state.on_key_inserted.clone();
                            let ins = k.insert_char;
                            state.pressed = Some((r, c));
                            let _ = InvalidateRect(Some(hwnd), None, false);
                            action = Some((cb, ins, is_done));
                            break 'outer;
                        }
                    }
                }
            }
            if let Some((cb, ins, is_done)) = action {
                if is_done {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                } else if let Some(callback) = cb {
                    if !ins.is_empty() {
                        callback(ins);
                    }
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let mut state = rc.borrow_mut();
            if state.pressed.is_some() {
                state.pressed = None;
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    };

    std::mem::forget(rc);
    result
}

unsafe fn paint(state: &KeyboardInner, hwnd: HWND, hdc: HDC) {
    let mut client = RECT::default();
    let _ = GetClientRect(hwnd, &mut client);
    let width = client.right - client.left;
    let height = client.bottom - client.top;
    if width <= 0 || height <= 0 {
        return;
    }

    let mem_dc = CreateCompatibleDC(Some(hdc));
    let mem_bmp: HBITMAP = CreateCompatibleBitmap(hdc, width, height);
    let old_bmp = SelectObject(mem_dc, mem_bmp.into());

    let colors = get_colors(is_dark_theme());
    let bg_brush = CreateSolidBrush(colors.bg);
    FillRect(mem_dc, &client, bg_brush);
    let _ = DeleteObject(bg_brush.into());

    SetBkMode(mem_dc, TRANSPARENT);

    for (r, row) in state.rows.iter().enumerate() {
        for (c, k) in row.iter().enumerate() {
            if k.token == "blank" {
                continue;
            }
            let is_hovered = state.hovered == Some((r, c));
            let is_pressed = state.pressed == Some((r, c));
            let active = is_hovered || is_pressed;

            let btn_bg = if active {
                colors.bg_selected
            } else {
                colors.bg_surface
            };
            let btn_text = if active {
                colors.text_selected
            } else {
                colors.text_primary
            };

            let btn_brush = CreateSolidBrush(btn_bg);
            let btn_pen = CreatePen(
                PS_SOLID,
                1,
                if is_hovered { colors.accent } else { colors.border },
            );
            let op = SelectObject(mem_dc, btn_pen.into());
            let ob = SelectObject(mem_dc, btn_brush.into());
            let _ = RoundRect(
                mem_dc,
                k.rect.left,
                k.rect.top,
                k.rect.right,
                k.rect.bottom,
                6,
                6,
            );
            SelectObject(mem_dc, op);
            SelectObject(mem_dc, ob);
            let _ = DeleteObject(btn_brush.into());
            let _ = DeleteObject(btn_pen.into());

            let font = if k.token == "space" {
                state.label_font
            } else {
                state.odia_font
            };
            let old_font = SelectObject(mem_dc, font.into());
            SetTextColor(mem_dc, btn_text);
            let mut tr = k.rect;
            let mut disp_w = to_utf16(k.display_char);
            DrawTextW(mem_dc, &mut disp_w, &mut tr, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            SelectObject(mem_dc, old_font);
        }
    }

    let _ = BitBlt(hdc, 0, 0, width, height, Some(mem_dc), 0, 0, SRCCOPY);
    SelectObject(mem_dc, old_bmp);
    let _ = DeleteObject(mem_bmp.into());
    let _ = DeleteDC(mem_dc);
}

