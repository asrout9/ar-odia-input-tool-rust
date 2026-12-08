use std::cell::RefCell;
use std::rc::Rc;

use odia_core::Candidate;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreatePen, CreateSolidBrush,
    DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, GetDC, GetMonitorInfoW, GetStockObject,
    GetTextExtentPoint32W, InvalidateRect, MonitorFromPoint, PtInRect, ReleaseDC, RoundRect,
    SelectObject, SetBkMode, SetTextColor, UpdateWindow, DT_CENTER, DT_LEFT, DT_NOPREFIX,
    DT_RIGHT, DT_SINGLELINE, DT_VCENTER, HBITMAP, HBRUSH, HDC, HFONT, HOLLOW_BRUSH, MONITORINFO,
    MONITOR_DEFAULTTONEAREST, NULL_PEN, PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};

const WM_MOUSELEAVE: u32 = 0x02A3;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, GetWindowLongPtrW, IsWindowVisible,
    LoadCursorW, RegisterClassExW, SetWindowLongPtrW, SetWindowPos, ShowWindow, CREATESTRUCTW,
    CS_DROPSHADOW, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, MA_NOACTIVATE,
    SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, WM_ERASEBKGND, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCCREATE, WM_NCDESTROY,
    WM_PAINT, WNDCLASSEXW, WS_CLIPSIBLINGS, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_POPUP,
};
use windows_core::PCWSTR;

use super::theme::{apply_window_rounding, create_badge_font, create_odia_font, get_colors, is_dark_theme, rgb};
use crate::constants::{to_utf16, to_utf16_z};

pub const VISIBLE_ITEMS: usize = 8;
pub const ITEM_HEIGHT: i32 = 36;
pub const WINDOW_WIDTH: i32 = 300;
pub const SCROLLBAR_WIDTH: i32 = 12;

#[derive(Clone, Copy)]
struct ItemRect {
    candidate_index: usize,
    bounds: RECT,
    badge_rect: RECT,
    text_rect: RECT,
    tag_rect: RECT,
}

struct CandidateInner {
    hwnd: Option<HWND>,
    candidates: Vec<Candidate>,
    visible_item_rects: Vec<ItemRect>,
    selected_idx: usize,
    hovered_idx: Option<usize>,
    scroll_offset: usize,
    dark_mode: bool,

    scrollbar_rect: RECT,
    scroll_thumb_rect: RECT,
    is_dragging_scroll: bool,
    drag_start_y: i32,
    drag_start_offset: usize,

    odia_font: HFONT,
    badge_font: HFONT,
    tag_font: HFONT,
    layout_width: i32,
    layout_height: i32,
    on_chosen: Option<Rc<dyn Fn(usize)>>,
}

impl Default for CandidateInner {
    fn default() -> Self {
        Self {
            hwnd: None,
            candidates: Vec::new(),
            visible_item_rects: Vec::new(),
            selected_idx: 0,
            hovered_idx: None,
            scroll_offset: 0,
            dark_mode: false,
            scrollbar_rect: RECT::default(),
            scroll_thumb_rect: RECT::default(),
            is_dragging_scroll: false,
            drag_start_y: 0,
            drag_start_offset: 0,
            odia_font: HFONT::default(),
            badge_font: HFONT::default(),
            tag_font: HFONT::default(),
            layout_width: WINDOW_WIDTH,
            layout_height: 100,
            on_chosen: None,
        }
    }
}

pub struct CandidateWindow {
    inner: Rc<RefCell<CandidateInner>>,
}

impl Default for CandidateWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for CandidateWindow {
    fn drop(&mut self) {
        self.destroy();
    }
}

impl CandidateWindow {
    pub fn new() -> Self {
        Self {
            inner: Rc::new(RefCell::new(CandidateInner::default())),
        }
    }

    pub fn create(&self, hinstance: HINSTANCE, parent: Option<HWND>) -> bool {
        let class_name = to_utf16_z("AR_Odia_Candidate_Window");
        let title = to_utf16_z("AR Odia Candidates");

        unsafe {
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW | CS_DROPSHADOW,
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
                WS_POPUP | WS_CLIPSIBLINGS,
                0,
                0,
                WINDOW_WIDTH,
                120,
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
            state.odia_font = create_odia_font(14, false);
            state.badge_font = create_badge_font(9);
            state.tag_font = create_badge_font(8);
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
                if !state.badge_font.0.is_null() {
                    let _ = DeleteObject(state.badge_font.into());
                    state.badge_font = HFONT::default();
                }
                if !state.tag_font.0.is_null() {
                    let _ = DeleteObject(state.tag_font.into());
                    state.tag_font = HFONT::default();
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

    pub fn set_on_candidate_chosen<F>(&self, cb: F)
    where
        F: Fn(usize) + 'static,
    {
        self.inner.borrow_mut().on_chosen = Some(Rc::new(cb));
    }

    pub fn show_candidates(&self, x: i32, y: i32, candidates: &[Candidate], selected_index: usize) {
        let (hwnd, layout_width, layout_height) = {
            let mut state = self.inner.borrow_mut();
            state.candidates = candidates.to_vec();
            if candidates.is_empty() {
                state.selected_idx = 0;
            } else {
                state.selected_idx = selected_index.min(candidates.len() - 1);
            }
            state.hovered_idx = None;
            state.scroll_offset = 0;
            let sel = state.selected_idx;
            ensure_visible(&mut state, sel);
            (state.hwnd, state.layout_width, state.layout_height)
        };

        let Some(hwnd) = hwnd else {
            return;
        };

        unsafe {
            let hmon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let _ = GetMonitorInfoW(hmon, &mut mi);

            let mut px = x;
            let mut py = y;
            if px < mi.rcWork.left {
                px = mi.rcWork.left + 4;
            }
            if px + layout_width > mi.rcWork.right {
                px = mi.rcWork.right - layout_width - 4;
            }
            if py + layout_height > mi.rcWork.bottom {
                py = py - layout_height - 30;
            }
            if py < mi.rcWork.top {
                py = mi.rcWork.top + 4;
            }

            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                px,
                py,
                layout_width,
                layout_height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            let _ = InvalidateRect(Some(hwnd), None, true);
            let _ = UpdateWindow(hwnd);
        }
    }

    pub fn hide(&self) {
        let hwnd = self.inner.borrow().hwnd;
        if let Some(h) = hwnd {
            unsafe {
                if IsWindowVisible(h).as_bool() {
                    let _ = ShowWindow(h, SW_HIDE);
                }
            }
        }
    }

    pub fn get_selected(&self) -> usize {
        self.inner.borrow().selected_idx
    }

    pub fn get_candidate_count(&self) -> usize {
        self.inner.borrow().candidates.len()
    }

    pub fn set_selected(&self, index: usize) {
        let hwnd = {
            let mut state = self.inner.borrow_mut();
            if index >= state.candidates.len() {
                return;
            }
            state.selected_idx = index;
            ensure_visible(&mut state, index);
            state.hwnd
        };
        if let Some(h) = hwnd {
            unsafe {
                let _ = InvalidateRect(Some(h), None, false);
            }
        }
    }

    pub fn page_up(&self) {
        let mut state = self.inner.borrow_mut();
        scroll_by(&mut state, -(VISIBLE_ITEMS as isize));
    }

    pub fn page_down(&self) {
        let mut state = self.inner.borrow_mut();
        scroll_by(&mut state, VISIBLE_ITEMS as isize);
    }

    pub fn get_visible_slot_index(&self, slot: usize) -> Option<usize> {
        let state = self.inner.borrow();
        if state.candidates.is_empty() {
            return None;
        }
        let offset_in_view = if slot == 0 { 9 } else { slot.saturating_sub(1) };
        let target_idx = state.scroll_offset + offset_in_view;
        if target_idx < state.candidates.len() {
            Some(target_idx)
        } else {
            None
        }
    }
}

fn recalculate_layout(state: &mut CandidateInner) {
    let Some(hwnd) = state.hwnd else {
        return;
    };
    if state.candidates.is_empty() {
        return;
    }

    state.dark_mode = is_dark_theme();
    let total = state.candidates.len();
    let max_visible = total.min(VISIBLE_ITEMS);
    let max_scroll = total.saturating_sub(max_visible);
    state.scroll_offset = state.scroll_offset.min(max_scroll);

    let mut max_text_width: i32 = 120;
    unsafe {
        let hdc = GetDC(Some(hwnd));
        let old_font = SelectObject(hdc, state.odia_font.into());
        for cand in &state.candidates {
            let w = to_utf16(&cand.word);
            let mut sz = windows::Win32::Foundation::SIZE::default();
            if !w.is_empty()
                && GetTextExtentPoint32W(hdc, &w, &mut sz).as_bool()
                && sz.cx > max_text_width
            {
                max_text_width = sz.cx;
            }
        }
        SelectObject(hdc, old_font);
        ReleaseDC(Some(hwnd), hdc);
    }

    let scrollbar_reserve = if total > VISIBLE_ITEMS {
        SCROLLBAR_WIDTH + 8
    } else {
        0
    };
    let calculated_width = 8 + 24 + 10 + max_text_width + 80 + scrollbar_reserve + 8;
    state.layout_width = calculated_width.clamp(WINDOW_WIDTH, 420);

    state.visible_item_rects.clear();
    let start_y = 6;
    let content_right = state.layout_width - 8 - scrollbar_reserve;

    for k in 0..max_visible {
        let idx = state.scroll_offset + k;
        let top = start_y + (k as i32) * ITEM_HEIGHT;
        let bottom = top + ITEM_HEIGHT - 2;

        let bounds = RECT {
            left: 6,
            top,
            right: content_right,
            bottom,
        };
        let badge_size = 20;
        let badge_top = top + (ITEM_HEIGHT - 2 - badge_size) / 2;
        let badge_rect = RECT {
            left: 12,
            top: badge_top,
            right: 12 + badge_size,
            bottom: badge_top + badge_size,
        };

        let tag_width = 54;
        let tag_height = 16;
        let tag_top = top + (ITEM_HEIGHT - 2 - tag_height) / 2;
        let tag_rect = RECT {
            left: content_right - tag_width - 6,
            top: tag_top,
            right: content_right - 6,
            bottom: tag_top + tag_height,
        };

        let text_rect = RECT {
            left: badge_rect.right + 10,
            top,
            right: tag_rect.left - 6,
            bottom,
        };

        state.visible_item_rects.push(ItemRect {
            candidate_index: idx,
            bounds,
            badge_rect,
            text_rect,
            tag_rect,
        });
    }

    let items_bottom = start_y + (max_visible as i32) * ITEM_HEIGHT;
    let footer_height = if total > VISIBLE_ITEMS { 22 } else { 6 };
    state.layout_height = items_bottom + footer_height;

    if total > VISIBLE_ITEMS {
        let sb_left = state.layout_width - SCROLLBAR_WIDTH - 6;
        let sb_top = 8;
        let sb_bottom = items_bottom - 4;
        state.scrollbar_rect = RECT {
            left: sb_left,
            top: sb_top,
            right: sb_left + SCROLLBAR_WIDTH,
            bottom: sb_bottom,
        };
        let track_h = sb_bottom - sb_top;
        let thumb_h = ((track_h * max_visible as i32) / total as i32).max(20);
        let thumb_top = if max_scroll > 0 {
            sb_top + ((track_h - thumb_h) * state.scroll_offset as i32) / (max_scroll as i32)
        } else {
            sb_top
        };
        state.scroll_thumb_rect = RECT {
            left: sb_left + 2,
            top: thumb_top,
            right: sb_left + SCROLLBAR_WIDTH - 2,
            bottom: thumb_top + thumb_h,
        };
    } else {
        state.scrollbar_rect = RECT::default();
        state.scroll_thumb_rect = RECT::default();
    }
}

fn ensure_visible(state: &mut CandidateInner, index: usize) {
    let total = state.candidates.len();
    if total == 0 {
        return;
    }
    let idx = index.min(total - 1);
    let max_visible = total.min(VISIBLE_ITEMS);

    if idx < state.scroll_offset {
        state.scroll_offset = idx;
    } else if idx >= state.scroll_offset + max_visible {
        state.scroll_offset = idx + 1 - max_visible;
    }
    recalculate_layout(state);
}

fn scroll_by(state: &mut CandidateInner, delta: isize) {
    let total = state.candidates.len();
    if total == 0 {
        return;
    }
    let max_visible = total.min(VISIBLE_ITEMS);
    let max_scroll = total.saturating_sub(max_visible) as isize;
    let new_offset = (state.scroll_offset as isize + delta).clamp(0, max_scroll) as usize;
    if new_offset != state.scroll_offset {
        state.scroll_offset = new_offset;
        recalculate_layout(state);
        if let Some(h) = state.hwnd {
            unsafe {
                let _ = InvalidateRect(Some(h), None, false);
            }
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

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const RefCell<CandidateInner>;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    if msg == WM_NCDESTROY {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        drop(Rc::from_raw(ptr));
        return LRESULT(0);
    }

    // Clone Rc so RefCell outlives any re-entrant call safely.
    let rc = Rc::from_raw(ptr);
    let rc_keep = rc.clone();
    std::mem::forget(rc_keep);
    let result = match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            {
                let state = rc.borrow();
                paint(&state, hwnd, hdc);
            }
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = loword(lparam.0 as usize);
            let y = hiword(lparam.0 as usize);
            {
                let mut state = rc.borrow_mut();
                if state.is_dragging_scroll {
                    let track_h = state.scrollbar_rect.bottom - state.scrollbar_rect.top;
                    let total = state.candidates.len();
                    let max_visible = total.min(VISIBLE_ITEMS);
                    let max_scroll = total.saturating_sub(max_visible).max(1) as i32;
                    let dy = y - state.drag_start_y;
                    let new_offset = (state.drag_start_offset as i32
                        + (dy * max_scroll) / track_h.max(1))
                    .clamp(0, max_scroll) as usize;
                    state.scroll_offset = new_offset;
                    recalculate_layout(&mut state);
                    let _ = InvalidateRect(Some(hwnd), None, false);
                } else {
                    let old_hovered = state.hovered_idx;
                    state.hovered_idx = state
                        .visible_item_rects
                        .iter()
                        .find(|r| PtInRect(&r.bounds, POINT { x, y }).as_bool())
                        .map(|r| r.candidate_index);
                    if state.hovered_idx != old_hovered {
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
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
            rc.borrow_mut().hovered_idx = None;
            let _ = InvalidateRect(Some(hwnd), None, false);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = loword(lparam.0 as usize);
            let y = hiword(lparam.0 as usize);
            let pt = POINT { x, y };

            let mut chosen_cb: Option<(Rc<dyn Fn(usize)>, usize)> = None;
            {
                let mut state = rc.borrow_mut();
                if !state.candidates.is_empty() && PtInRect(&state.scrollbar_rect, pt).as_bool() {
                    if PtInRect(&state.scroll_thumb_rect, pt).as_bool() {
                        state.is_dragging_scroll = true;
                        state.drag_start_y = y;
                        state.drag_start_offset = state.scroll_offset;
                        SetCapture(hwnd);
                    } else if y < state.scroll_thumb_rect.top {
                        scroll_by(&mut state, -(VISIBLE_ITEMS as isize));
                    } else if y > state.scroll_thumb_rect.bottom {
                        scroll_by(&mut state, VISIBLE_ITEMS as isize);
                    }
                } else if let Some(idx) = state
                    .visible_item_rects
                    .iter()
                    .find(|r| PtInRect(&r.bounds, pt).as_bool())
                    .map(|r| r.candidate_index)
                {
                    state.selected_idx = idx;
                    if let Some(cb) = &state.on_chosen {
                        chosen_cb = Some((cb.clone(), idx));
                    }
                }
            }
            if let Some((cb, idx)) = chosen_cb {
                cb(idx);
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let mut state = rc.borrow_mut();
            if state.is_dragging_scroll {
                state.is_dragging_scroll = false;
                let _ = ReleaseCapture();
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = hiword(wparam.0) as i16;
            let step = if delta > 0 { -2 } else { 2 };
            let mut state = rc.borrow_mut();
            scroll_by(&mut state, step);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    };

    // Do not drop `rc` here; `WM_NCDESTROY` owns that ref.
    std::mem::forget(rc);
    result
}

unsafe fn paint(state: &CandidateInner, hwnd: HWND, hdc: HDC) {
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

    let colors = get_colors(state.dark_mode);

    let bg_brush: HBRUSH = CreateSolidBrush(colors.bg);
    FillRect(mem_dc, &client, bg_brush);
    let _ = DeleteObject(bg_brush.into());

    let border_pen = CreatePen(PS_SOLID, 1, colors.border);
    let old_pen = SelectObject(mem_dc, border_pen.into());
    let old_brush = SelectObject(mem_dc, GetStockObject(HOLLOW_BRUSH));
    let _ = RoundRect(
        mem_dc,
        client.left,
        client.top,
        client.right,
        client.bottom,
        12,
        12,
    );
    SelectObject(mem_dc, old_pen);
    SelectObject(mem_dc, old_brush);
    let _ = DeleteObject(border_pen.into());

    SetBkMode(mem_dc, TRANSPARENT);

    for (k, r) in state.visible_item_rects.iter().enumerate() {
        let Some(cand) = state.candidates.get(r.candidate_index) else {
            continue;
        };
        let is_selected = r.candidate_index == state.selected_idx;
        let is_hovered = state.hovered_idx == Some(r.candidate_index) && !is_selected;

        if is_selected {
            let sel_brush = CreateSolidBrush(colors.bg_selected);
            let sel_pen = CreatePen(PS_SOLID, 1, colors.bg_selected);
            let op = SelectObject(mem_dc, sel_pen.into());
            let ob = SelectObject(mem_dc, sel_brush.into());
            let _ = RoundRect(
                mem_dc,
                r.bounds.left,
                r.bounds.top,
                r.bounds.right,
                r.bounds.bottom,
                8,
                8,
            );
            SelectObject(mem_dc, op);
            SelectObject(mem_dc, ob);
            let _ = DeleteObject(sel_brush.into());
            let _ = DeleteObject(sel_pen.into());
        } else if is_hovered {
            let hov_brush = CreateSolidBrush(colors.bg_surface);
            let hov_pen = CreatePen(PS_SOLID, 1, colors.border);
            let op = SelectObject(mem_dc, hov_pen.into());
            let ob = SelectObject(mem_dc, hov_brush.into());
            let _ = RoundRect(
                mem_dc,
                r.bounds.left,
                r.bounds.top,
                r.bounds.right,
                r.bounds.bottom,
                8,
                8,
            );
            SelectObject(mem_dc, op);
            SelectObject(mem_dc, ob);
            let _ = DeleteObject(hov_brush.into());
            let _ = DeleteObject(hov_pen.into());
        }

        let slot_num = k + 1;
        let slot_label = if slot_num < 10 {
            slot_num.to_string()
        } else {
            "0".to_string()
        };
        let badge_brush = CreateSolidBrush(if is_selected {
            rgb(255, 255, 255)
        } else {
            colors.badge_bg
        });
        let op = SelectObject(mem_dc, GetStockObject(NULL_PEN));
        let ob = SelectObject(mem_dc, badge_brush.into());
        let _ = RoundRect(
            mem_dc,
            r.badge_rect.left,
            r.badge_rect.top,
            r.badge_rect.right,
            r.badge_rect.bottom,
            6,
            6,
        );
        SelectObject(mem_dc, op);
        SelectObject(mem_dc, ob);
        let _ = DeleteObject(badge_brush.into());

        let old_font = SelectObject(mem_dc, state.badge_font.into());
        SetTextColor(
            mem_dc,
            if is_selected {
                colors.bg_selected
            } else {
                colors.badge_text
            },
        );
        let mut badge_rc = r.badge_rect;
        let mut slot_w = to_utf16(&slot_label);
        DrawTextW(mem_dc, &mut slot_w, &mut badge_rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

        SelectObject(mem_dc, state.odia_font.into());
        SetTextColor(
            mem_dc,
            if is_selected {
                colors.text_selected
            } else {
                colors.text_primary
            },
        );
        let mut tr = r.text_rect;
        let mut word_w = to_utf16(&cand.word);
        DrawTextW(
            mem_dc,
            &mut word_w,
            &mut tr,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );

        if !cand.tag.is_empty() {
            SelectObject(mem_dc, state.tag_font.into());
            SetTextColor(
                mem_dc,
                if is_selected {
                    rgb(220, 235, 255)
                } else {
                    colors.text_secondary
                },
            );
            let mut tgr = r.tag_rect;
            let mut tag_w = to_utf16(&cand.tag);
            DrawTextW(mem_dc, &mut tag_w, &mut tgr, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
        }

        SelectObject(mem_dc, old_font);
    }

    let total = state.candidates.len();
    if total > VISIBLE_ITEMS {
        let track_brush = CreateSolidBrush(colors.bg_surface);
        let op = SelectObject(mem_dc, GetStockObject(NULL_PEN));
        let ob = SelectObject(mem_dc, track_brush.into());
        let _ = RoundRect(
            mem_dc,
            state.scrollbar_rect.left,
            state.scrollbar_rect.top,
            state.scrollbar_rect.right,
            state.scrollbar_rect.bottom,
            6,
            6,
        );
        SelectObject(mem_dc, ob);
        let _ = DeleteObject(track_brush.into());

        let thumb_col = if state.is_dragging_scroll {
            colors.accent
        } else {
            colors.border
        };
        let thumb_brush = CreateSolidBrush(thumb_col);
        let ob = SelectObject(mem_dc, thumb_brush.into());
        let _ = RoundRect(
            mem_dc,
            state.scroll_thumb_rect.left,
            state.scroll_thumb_rect.top,
            state.scroll_thumb_rect.right,
            state.scroll_thumb_rect.bottom,
            6,
            6,
        );
        SelectObject(mem_dc, op);
        SelectObject(mem_dc, ob);
        let _ = DeleteObject(thumb_brush.into());

        let old_font = SelectObject(mem_dc, state.tag_font.into());
        SetTextColor(mem_dc, colors.text_secondary);
        let first_shown = state.scroll_offset + 1;
        let last_shown = total.min(state.scroll_offset + VISIBLE_ITEMS);
        let footer = format!("▲ {}-{} of {} ▼ (Scroll/PgUp/PgDn)", first_shown, last_shown, total);
        let mut footer_w = to_utf16(&footer);
        let mut footer_rc = RECT {
            left: 12,
            top: client.bottom - 20,
            right: client.right - 12,
            bottom: client.bottom - 4,
        };
        DrawTextW(
            mem_dc,
            &mut footer_w,
            &mut footer_rc,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        SelectObject(mem_dc, old_font);
    }

    let _ = BitBlt(hdc, 0, 0, width, height, Some(mem_dc), 0, 0, SRCCOPY);
    SelectObject(mem_dc, old_bmp);
    let _ = DeleteObject(mem_bmp.into());
    let _ = DeleteDC(mem_dc);
}

