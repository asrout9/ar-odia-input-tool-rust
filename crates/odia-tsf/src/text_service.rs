use std::cell::{Cell, RefCell};
use std::mem::ManuallyDrop;
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::sync::atomic::Ordering;

use odia_core::{Candidate, TransliterationOptions, Transliterator};
use windows::Win32::Foundation::{E_INVALIDARG, HINSTANCE, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, GetKeyboardState, VK_BACK, VK_CONTROL, VK_DECIMAL, VK_DOWN, VK_ESCAPE, VK_F1,
    VK_LCONTROL, VK_LEFT, VK_LMENU, VK_LWIN, VK_MENU, VK_NEXT, VK_NUMPAD0, VK_NUMPAD9, VK_OEM_1,
    VK_OEM_2, VK_OEM_COMMA, VK_OEM_PERIOD, VK_PRIOR, VK_RCONTROL, VK_RIGHT, VK_RMENU, VK_RWIN,
    VK_RETURN, VK_SHIFT, VK_SPACE, VK_UP,
};
use windows::Win32::UI::TextServices::{
    ITfComposition, ITfCompositionSink, ITfCompositionSink_Impl, ITfContext, ITfContextComposition,
    ITfDocumentMgr, ITfEditSession, ITfEditSession_Impl, ITfInsertAtSelection, ITfKeyEventSink,
    ITfKeyEventSink_Impl, ITfKeystrokeMgr, ITfRange, ITfSource, ITfTextInputProcessor,
    ITfTextInputProcessor_Impl, ITfThreadMgr, ITfThreadMgrEventSink, ITfThreadMgrEventSink_Impl,
    INSERT_TEXT_AT_SELECTION_FLAGS, TF_AE_NONE, TF_ANCHOR_END, TF_CONTEXT_EDIT_CONTEXT_FLAGS,
    TF_DEFAULT_SELECTION, TF_ES_ASYNC, TF_ES_READ, TF_ES_READWRITE, TF_ES_SYNC,
    TF_E_SYNCHRONOUS, TF_IAS_QUERYONLY, TF_INVALID_COOKIE, TF_SELECTION, TF_SELECTIONSTYLE,
    TS_SD_READONLY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCaretPos as win_get_caret_pos, GetClassNameW, GetClientRect, GetForegroundWindow,
    GetGUIThreadInfo, GetParent, GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId,
    SendMessageTimeoutW, CB_GETDROPPEDSTATE, ES_READONLY, GUITHREADINFO, GUI_INMENUMODE,
    GUI_POPUPMENUMODE, GUI_SYSTEMMENUMODE, GWL_STYLE, SMTO_ABORTIFHUNG,
};
use windows_core::{implement, BOOL, IUnknownImpl, Interface, Ref, Result, GUID};

use crate::constants::{to_utf16, DANDA, DOUBLE_DANDA};
use crate::ui::candidate_window::CandidateWindow;
use crate::ui::visual_keyboard::VisualKeyboardWindow;
use crate::{DLL_HINSTANCE, DLL_REF_COUNT};

static EMBEDDED_BUNDLE: &[u8] = include_bytes!("../../../data/odia_bundle.bin");

const EM_GETSEL: u32 = 0x00B0;
const EM_POSFROMCHAR: u32 = 0x00D6;

#[derive(Clone)]
enum EditAction {
    Update(Vec<u16>),
    Commit(Vec<u16>),
    Cancel,
    GetPos,
    ReplacePrevDanda(Vec<u16>),
}

#[derive(Default)]
struct ServiceState {
    thread_mgr: Option<ITfThreadMgr>,
    tf_client_id: u32,
    thread_mgr_sink_cookie: u32,
    composition: Option<ITfComposition>,
    composing_buffer: String,
    active_candidates: Vec<Candidate>,
    transliterator: Transliterator,
    last_caret_pos: POINT,
    initialized: bool,
    last_was_standalone_danda: bool,
}

impl ServiceState {
    fn new() -> Self {
        Self {
            thread_mgr_sink_cookie: TF_INVALID_COOKIE,
            ..Default::default()
        }
    }
}

/// Separate lightweight `ITfCompositionSink` proxy to break COM reference cycles.
#[implement(ITfCompositionSink)]
struct CompositionSinkProxy {
    state: Weak<RefCell<ServiceState>>,
    candidate_window: Weak<CandidateWindow>,
}

impl ITfCompositionSink_Impl for CompositionSinkProxy_Impl {
    fn OnCompositionTerminated(
        &self,
        _ecwrite: u32,
        pcomposition: Ref<ITfComposition>,
    ) -> Result<()> {
        if let Some(state_rc) = self.state.upgrade() {
            if let Ok(mut st) = state_rc.try_borrow_mut() {
                let matches = match (&st.composition, pcomposition.as_ref()) {
                    (Some(cur), Some(term)) => cur.as_raw() == term.as_raw(),
                    _ => false,
                };
                if matches {
                    st.composition = None;
                }
                st.composing_buffer.clear();
                st.active_candidates.clear();
            }
        }
        if let Some(cw) = self.candidate_window.upgrade() {
            cw.hide();
        }
        Ok(())
    }
}

#[implement(ITfEditSession)]
struct CTextEditSession {
    context: ITfContext,
    state: Rc<RefCell<ServiceState>>,
    sink: ITfCompositionSink,
    action: EditAction,
    out_pt: Cell<POINT>,
}

impl CTextEditSession {
    fn result_point(&self) -> POINT {
        self.out_pt.get()
    }
}

impl ITfEditSession_Impl for CTextEditSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        unsafe {
            match &self.action {
                EditAction::Update(text_w) => {
                    let existing_comp = self.state.borrow().composition.clone();
                    let mut active_range: Option<ITfRange> = None;

                    if let Some(comp) = existing_comp {
                        if let Ok(r) = comp.GetRange() {
                            active_range = Some(r);
                        }
                    } else {
                        let mut sel = [TF_SELECTION::default()];
                        let mut fetched = 0u32;
                        let mut range: Option<ITfRange> = None;
                        if self
                            .context
                            .GetSelection(ec, TF_DEFAULT_SELECTION, &mut sel, &mut fetched)
                            .is_ok()
                            && fetched > 0
                        {
                            range = ManuallyDrop::into_inner(std::ptr::read(&sel[0].range));
                        } else if let Ok(insert) = self.context.cast::<ITfInsertAtSelection>() {
                            if let Ok(r) =
                                insert.InsertTextAtSelection(ec, TF_IAS_QUERYONLY, &[])
                            {
                                range = Some(r);
                            }
                        }

                        if let Some(r) = range {
                            if let Ok(ctx_comp) = self.context.cast::<ITfContextComposition>() {
                                if let Ok(comp) = ctx_comp.StartComposition(ec, &r, &self.sink) {
                                    self.state.borrow_mut().composition = Some(comp);
                                }
                            }
                            active_range = Some(r);
                        }
                    }

                    if let Some(range) = active_range {
                        let _ = range.SetText(ec, 0, text_w);
                        let sel = [TF_SELECTION {
                            range: ManuallyDrop::new(Some(range.clone())),
                            style: TF_SELECTIONSTYLE {
                                ase: TF_AE_NONE,
                                fInterimChar: BOOL(1),
                            },
                        }];
                        let _ = self.context.SetSelection(ec, &sel);
                        let _ = ManuallyDrop::into_inner(std::ptr::read(&sel[0].range));
                    }
                }
                EditAction::Commit(text_w) => {
                    let comp_opt = self.state.borrow_mut().composition.take();
                    if let Some(comp) = comp_opt {
                        if let Ok(range) = comp.GetRange() {
                            let _ = range.SetText(ec, 0, text_w);
                            let _ = range.Collapse(ec, TF_ANCHOR_END);
                            let sel = [TF_SELECTION {
                                range: ManuallyDrop::new(Some(range.clone())),
                                style: TF_SELECTIONSTYLE {
                                    ase: TF_AE_NONE,
                                    fInterimChar: BOOL(0),
                                },
                            }];
                            let _ = self.context.SetSelection(ec, &sel);
                            let _ = ManuallyDrop::into_inner(std::ptr::read(&sel[0].range));
                        }
                        let _ = comp.EndComposition(ec);
                    } else {
                        let mut sel = [TF_SELECTION::default()];
                        let mut fetched = 0u32;
                        if self
                            .context
                            .GetSelection(ec, TF_DEFAULT_SELECTION, &mut sel, &mut fetched)
                            .is_ok()
                            && fetched > 0
                        {
                            if let Some(range) =
                                ManuallyDrop::into_inner(std::ptr::read(&sel[0].range))
                            {
                                let _ = range.SetText(ec, 0, text_w);
                                let _ = range.Collapse(ec, TF_ANCHOR_END);
                                let new_sel = [TF_SELECTION {
                                    range: ManuallyDrop::new(Some(range.clone())),
                                    style: TF_SELECTIONSTYLE::default(),
                                }];
                                let _ = self.context.SetSelection(ec, &new_sel);
                                let _ = ManuallyDrop::into_inner(std::ptr::read(&new_sel[0].range));
                            }
                        } else if let Ok(insert) = self.context.cast::<ITfInsertAtSelection>() {
                            if let Ok(range) = insert.InsertTextAtSelection(
                                ec,
                                INSERT_TEXT_AT_SELECTION_FLAGS(0),
                                text_w,
                            ) {
                                let _ = range.Collapse(ec, TF_ANCHOR_END);
                                let new_sel = [TF_SELECTION {
                                    range: ManuallyDrop::new(Some(range.clone())),
                                    style: TF_SELECTIONSTYLE::default(),
                                }];
                                let _ = self.context.SetSelection(ec, &new_sel);
                                let _ = ManuallyDrop::into_inner(std::ptr::read(&new_sel[0].range));
                            }
                        }
                    }
                }
                EditAction::Cancel => {
                    let comp_opt = self.state.borrow_mut().composition.take();
                    if let Some(comp) = comp_opt {
                        if let Ok(range) = comp.GetRange() {
                            let _ = range.SetText(ec, 0, &[]);
                        }
                        let _ = comp.EndComposition(ec);
                    }
                }
                EditAction::GetPos => {
                    let existing_comp = self.state.borrow().composition.clone();
                    let range = if let Some(comp) = existing_comp {
                        comp.GetRange().ok()
                    } else {
                        let mut sel = [TF_SELECTION::default()];
                        let mut fetched = 0u32;
                        if self
                            .context
                            .GetSelection(ec, TF_DEFAULT_SELECTION, &mut sel, &mut fetched)
                            .is_ok()
                            && fetched > 0
                        {
                            ManuallyDrop::into_inner(std::ptr::read(&sel[0].range))
                        } else {
                            None
                        }
                    };

                    if let Some(r) = range {
                        let mut pt = POINT::default();
                        if let Ok(caret_range) = r.Clone() {
                            let _ = caret_range.Collapse(ec, TF_ANCHOR_END);
                            if let Ok(view) = self.context.GetActiveView() {
                                let mut rc = RECT::default();
                                let mut clipped = BOOL(0);
                                if view
                                    .GetTextExt(ec, &caret_range, &mut rc, &mut clipped)
                                    .is_ok()
                                    && (rc.left != 0 || rc.top != 0 || rc.right != 0 || rc.bottom != 0)
                                {
                                    pt = POINT {
                                        x: rc.left,
                                        y: rc.bottom + 4,
                                    };
                                }
                            }
                        }
                        if pt.x == 0 && pt.y == 0 {
                            if let Ok(view) = self.context.GetActiveView() {
                                let mut rc = RECT::default();
                                let mut clipped = BOOL(0);
                                if view.GetTextExt(ec, &r, &mut rc, &mut clipped).is_ok()
                                    && (rc.left != 0 || rc.top != 0 || rc.right != 0 || rc.bottom != 0)
                                {
                                    pt = POINT {
                                        x: rc.left,
                                        y: rc.bottom + 4,
                                    };
                                }
                            }
                        }
                        self.out_pt.set(pt);
                    }
                }
                EditAction::ReplacePrevDanda(text_w) => {
                    let mut sel = [TF_SELECTION::default()];
                    let mut fetched = 0u32;
                    if self
                        .context
                        .GetSelection(ec, TF_DEFAULT_SELECTION, &mut sel, &mut fetched)
                        .is_ok()
                        && fetched > 0
                    {
                        if let Some(range) =
                            ManuallyDrop::into_inner(std::ptr::read(&sel[0].range))
                        {
                            let mut moved = 0i32;
                            let _ = range.ShiftStart(ec, -2, &mut moved, std::ptr::null());
                            let _ = range.SetText(ec, 0, text_w);
                            let _ = range.Collapse(ec, TF_ANCHOR_END);
                            let new_sel = [TF_SELECTION {
                                range: ManuallyDrop::new(Some(range.clone())),
                                style: TF_SELECTIONSTYLE::default(),
                            }];
                            let _ = self.context.SetSelection(ec, &new_sel);
                            let _ = ManuallyDrop::into_inner(std::ptr::read(&new_sel[0].range));
                        }
                    }
                }
            }
            Ok(())
        }
    }
}

#[implement(
    ITfTextInputProcessor,
    ITfThreadMgrEventSink,
    ITfKeyEventSink,
    ITfCompositionSink
)]
pub struct AROdiaTextService {
    state: Rc<RefCell<ServiceState>>,
    candidate_window: Rc<CandidateWindow>,
    keyboard_window: Rc<VisualKeyboardWindow>,
    comp_sink: ITfCompositionSink,
}

impl AROdiaTextService {
    pub fn new() -> Self {
        DLL_REF_COUNT.fetch_add(1, Ordering::SeqCst);
        let state = Rc::new(RefCell::new(ServiceState::new()));
        let candidate_window = Rc::new(CandidateWindow::new());
        let keyboard_window = Rc::new(VisualKeyboardWindow::new());
        let comp_sink: ITfCompositionSink = CompositionSinkProxy {
            state: Rc::downgrade(&state),
            candidate_window: Rc::downgrade(&candidate_window),
        }
        .into();

        Self {
            state,
            candidate_window,
            keyboard_window,
            comp_sink,
        }
    }

    fn request_edit_session(&self, pic: &ITfContext, action: EditAction, flags: TF_CONTEXT_EDIT_CONTEXT_FLAGS) {
        let tf_client_id = self.state.borrow().tf_client_id;
        let session: ITfEditSession = CTextEditSession {
            context: pic.clone(),
            state: self.state.clone(),
            sink: self.comp_sink.clone(),
            action,
            out_pt: Cell::new(POINT::default()),
        }
        .into();

        unsafe {
            match pic.RequestEditSession(tf_client_id, &session, flags) {
                Ok(hr) if hr == TF_E_SYNCHRONOUS && flags != TF_ES_ASYNC | TF_ES_READWRITE => {
                    let _ = pic.RequestEditSession(tf_client_id, &session, TF_ES_ASYNC | TF_ES_READWRITE);
                }
                Err(e) if e.code() == TF_E_SYNCHRONOUS || (flags & TF_ES_SYNC) != TF_CONTEXT_EDIT_CONTEXT_FLAGS(0) => {
                    if flags != TF_ES_ASYNC | TF_ES_READWRITE {
                        let _ = pic.RequestEditSession(tf_client_id, &session, TF_ES_ASYNC | TF_ES_READWRITE);
                    }
                }
                _ => {}
            }
        }
    }

    fn get_caret_pos(&self, pic: Option<&ITfContext>) -> POINT {
        let mut pt = POINT::default();

        if let Some(ctx) = pic {
            let tf_client_id = self.state.borrow().tf_client_id;
            let impl_session = CTextEditSession {
                context: ctx.clone(),
                state: self.state.clone(),
                sink: self.comp_sink.clone(),
                action: EditAction::GetPos,
                out_pt: Cell::new(POINT::default()),
            };
            let com_obj = windows_core::ComObject::new(impl_session);
            let session: ITfEditSession = com_obj.to_interface();
            unsafe {
                if let Ok(hr) = ctx.RequestEditSession(tf_client_id, &session, TF_ES_SYNC | TF_ES_READ) {
                    if hr.is_ok() {
                        pt = com_obj.result_point();
                    }
                }
            }
        }

        if pt.x == 0 && pt.y == 0 {
            unsafe {
                let h_fg = GetForegroundWindow();
                let thread_id = if !h_fg.is_invalid() && !h_fg.0.is_null() {
                    GetWindowThreadProcessId(h_fg, None)
                } else {
                    0
                };
                let mut gti = GUITHREADINFO {
                    cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
                    ..Default::default()
                };
                if GetGUIThreadInfo(thread_id, &mut gti).is_ok() {
                    let mut target = if !gti.hwndCaret.is_invalid() && !gti.hwndCaret.0.is_null() {
                        gti.hwndCaret
                    } else {
                        gti.hwndFocus
                    };
                    if target.is_invalid() || target.0.is_null() {
                        target = h_fg;
                    }
                    if !target.is_invalid() && !target.0.is_null() {
                        if (gti.rcCaret.right > gti.rcCaret.left
                            || gti.rcCaret.bottom > gti.rcCaret.top)
                            || (gti.rcCaret.left != 0 || gti.rcCaret.top != 0)
                        {
                            let mut caret_pt = POINT {
                                x: gti.rcCaret.left,
                                y: gti.rcCaret.bottom + 4,
                            };
                            let _ = ClientToScreen(target, &mut caret_pt);
                            pt = caret_pt;
                        } else {
                            let mut sel_start: u32 = 0;
                            let mut sel_end: u32 = 0;
                            if SendMessageTimeoutW(
                                target,
                                EM_GETSEL,
                                WPARAM(&mut sel_start as *mut u32 as usize),
                                LPARAM(&mut sel_end as *mut u32 as isize),
                                SMTO_ABORTIFHUNG,
                                50,
                                None,
                            )
                            .0 != 0
                            {
                                let mut pos: usize = 0;
                                if SendMessageTimeoutW(
                                    target,
                                    EM_POSFROMCHAR,
                                    WPARAM(sel_start as usize),
                                    LPARAM(0),
                                    SMTO_ABORTIFHUNG,
                                    50,
                                    Some(&mut pos),
                                )
                                .0 != 0
                                    && pos != usize::MAX
                                {
                                    let px = (pos & 0xFFFF) as i16 as i32;
                                    let py = ((pos >> 16) & 0xFFFF) as i16 as i32;
                                    let mut caret_pt = POINT { x: px, y: py + 24 };
                                    let _ = ClientToScreen(target, &mut caret_pt);
                                    pt = caret_pt;
                                }
                            }

                            if pt.x == 0 && pt.y == 0 {
                                let mut local = POINT::default();
                                if win_get_caret_pos(&mut local).is_ok()
                                    && (local.x != 0 || local.y != 0)
                                {
                                    let _ = ClientToScreen(target, &mut local);
                                    pt = POINT {
                                        x: local.x,
                                        y: local.y + 20,
                                    };
                                }
                            }

                            if pt.x == 0 && pt.y == 0 {
                                let mut rc_client = RECT::default();
                                let _ = GetClientRect(target, &mut rc_client);
                                let mut bottom_pt = POINT {
                                    x: rc_client.left + 8,
                                    y: rc_client.bottom + 4,
                                };
                                let _ = ClientToScreen(target, &mut bottom_pt);
                                pt = bottom_pt;
                            }
                        }
                    }
                }
            }
        }

        let mut st = self.state.borrow_mut();
        if pt.x == 0 && pt.y == 0 {
            if st.last_caret_pos.x != 0 || st.last_caret_pos.y != 0 {
                pt = st.last_caret_pos;
            } else {
                unsafe {
                    let h_fg = GetForegroundWindow();
                    if !h_fg.is_invalid() && !h_fg.0.is_null() {
                        let mut rc = RECT::default();
                        if GetWindowRect(h_fg, &mut rc).is_ok() {
                            pt = POINT {
                                x: rc.left + 30,
                                y: rc.bottom - 80,
                            };
                        }
                    }
                }
            }
        } else {
            st.last_caret_pos = pt;
        }
        pt
    }

    fn update_composition(&self, pic: &ITfContext) {
        if is_non_text_or_dropdown_control(Some(pic)) {
            self.state.borrow_mut().active_candidates.clear();
            self.candidate_window.hide();
            return;
        }

        let (display_w, candidates) = {
            let mut st = self.state.borrow_mut();
            let opt = TransliterationOptions {
                max_candidates: 25,
                ..Default::default()
            };
            let candidates = st.transliterator.transliterate(&st.composing_buffer, &opt);
            let display_text = candidates
                .first()
                .map(|c| c.word.clone())
                .unwrap_or_else(|| st.composing_buffer.clone());
            st.active_candidates = candidates.clone();
            (to_utf16(&display_text), candidates)
        };

        self.request_edit_session(pic, EditAction::Update(display_w), TF_ES_SYNC | TF_ES_READWRITE);

        if !candidates.is_empty() {
            let pt = self.get_caret_pos(Some(pic));
            self.candidate_window.show_candidates(pt.x, pt.y, &candidates, 0);
        } else {
            self.candidate_window.hide();
        }
    }

    fn commit_candidate(&self, index: usize, pic: Option<&ITfContext>, suffix: &str) {
        commit_candidate_shared(&self.state, &self.candidate_window, &self.comp_sink, index, pic, suffix);
    }

    fn cancel_composition(&self, pic: Option<&ITfContext>) {
        if let Some(ctx) = pic {
            self.request_edit_session(ctx, EditAction::Cancel, TF_ES_SYNC | TF_ES_READWRITE);
        }
        let mut st = self.state.borrow_mut();
        st.composing_buffer.clear();
        st.active_candidates.clear();
        st.last_was_standalone_danda = false;
        drop(st);
        self.candidate_window.hide();
    }

    fn deactivate_inner(&self) {
        let (initialized, thread_mgr, tf_client_id, cookie) = {
            let mut st = self.state.borrow_mut();
            if !st.initialized {
                return;
            }
            st.initialized = false;
            st.last_caret_pos = POINT::default();
            let tm = st.thread_mgr.take();
            let cid = st.tf_client_id;
            st.tf_client_id = 0;
            let cookie = st.thread_mgr_sink_cookie;
            st.thread_mgr_sink_cookie = TF_INVALID_COOKIE;
            (true, tm, cid, cookie)
        };

        if !initialized {
            return;
        }

        self.candidate_window.destroy();
        self.keyboard_window.destroy();

        if let Some(tm) = thread_mgr {
            unsafe {
                if let Ok(keystroke_mgr) = tm.cast::<ITfKeystrokeMgr>() {
                    let _ = keystroke_mgr.UnadviseKeyEventSink(tf_client_id);
                }
                if cookie != TF_INVALID_COOKIE {
                    if let Ok(src) = tm.cast::<ITfSource>() {
                        let _ = src.UnadviseSink(cookie);
                    }
                }
            }
        }
    }
}

impl Drop for AROdiaTextService {
    fn drop(&mut self) {
        self.deactivate_inner();
        DLL_REF_COUNT.fetch_sub(1, Ordering::SeqCst);
    }
}

fn commit_candidate_shared(
    state_rc: &Rc<RefCell<ServiceState>>,
    candidate_window: &CandidateWindow,
    comp_sink: &ITfCompositionSink,
    index: usize,
    pic: Option<&ITfContext>,
    suffix: &str,
) {
    let (commit_text, tf_client_id) = {
        let mut st = state_rc.borrow_mut();
        let text = if let Some(chosen) = st.active_candidates.get(index).map(|c| c.word.clone()) {
            let buf = st.composing_buffer.clone();
            st.transliterator.record_user_choice(&buf, &chosen);
            format!("{}{}", chosen, suffix)
        } else if !st.composing_buffer.is_empty() {
            format!("{}{}", st.composing_buffer, suffix)
        } else {
            String::new()
        };
        st.composing_buffer.clear();
        st.active_candidates.clear();
        (text, st.tf_client_id)
    };

    if !commit_text.is_empty() {
        if let Some(ctx) = pic {
            let session: ITfEditSession = CTextEditSession {
                context: ctx.clone(),
                state: state_rc.clone(),
                sink: comp_sink.clone(),
                action: EditAction::Commit(to_utf16(&commit_text)),
                out_pt: Cell::new(POINT::default()),
            }
            .into();
            unsafe {
                match ctx.RequestEditSession(tf_client_id, &session, TF_ES_SYNC | TF_ES_READWRITE) {
                    Ok(hr) if hr == TF_E_SYNCHRONOUS => {
                        let _ = ctx.RequestEditSession(tf_client_id, &session, TF_ES_ASYNC | TF_ES_READWRITE);
                    }
                    Err(_) => {
                        let _ = ctx.RequestEditSession(tf_client_id, &session, TF_ES_ASYNC | TF_ES_READWRITE);
                    }
                    _ => {}
                }
            }
        }
    }

    candidate_window.hide();
}

impl ITfTextInputProcessor_Impl for AROdiaTextService_Impl {
    fn Activate(&self, ptim: Ref<ITfThreadMgr>, tid: u32) -> Result<()> {
        let Some(tm) = ptim.as_ref() else {
            return Err(E_INVALIDARG.into());
        };

        let sink_tm: ITfThreadMgrEventSink = self.as_interface::<ITfThreadMgrEventSink>().to_owned();
        let sink_key: ITfKeyEventSink = self.as_interface::<ITfKeyEventSink>().to_owned();

        let mut cookie = TF_INVALID_COOKIE;
        unsafe {
            if let Ok(src) = tm.cast::<ITfSource>() {
                if let Ok(c) = src.AdviseSink(&ITfThreadMgrEventSink::IID, &sink_tm) {
                    cookie = c;
                }
            }
            if let Ok(ks) = tm.cast::<ITfKeystrokeMgr>() {
                let _ = ks.AdviseKeyEventSink(tid, &sink_key, true);
            }
        }

        let bundle_path = find_bundle_path();
        {
            let mut st = self.state.borrow_mut();
            st.thread_mgr = Some(tm.clone());
            st.tf_client_id = tid;
            st.thread_mgr_sink_cookie = cookie;

            if !(bundle_path.exists() && st.transliterator.initialize(&bundle_path)) {
                let _ = st.transliterator.initialize_from_bytes(EMBEDDED_BUNDLE);
            }
            st.initialized = true;
        }

        let hinst = HINSTANCE(DLL_HINSTANCE.load(Ordering::Relaxed) as *mut _);
        self.candidate_window.create(hinst, None);
        self.keyboard_window.create(hinst, None);

        {
            let state_weak = Rc::downgrade(&self.state);
            let cw_weak = Rc::downgrade(&self.candidate_window);
            let comp_sink = self.comp_sink.clone();
            self.candidate_window.set_on_candidate_chosen(move |idx| {
                let (Some(state_rc), Some(cw)) = (state_weak.upgrade(), cw_weak.upgrade()) else {
                    return;
                };
                let tm_opt = state_rc.borrow().thread_mgr.clone();
                if let Some(tm) = tm_opt {
                    unsafe {
                        if let Ok(pdim) = tm.GetFocus() {
                            if let Ok(pic) = pdim.GetTop() {
                                commit_candidate_shared(&state_rc, &cw, &comp_sink, idx, Some(&pic), "");
                            }
                        }
                    }
                }
            });
        }

        {
            let state_weak = Rc::downgrade(&self.state);
            let comp_sink = self.comp_sink.clone();
            self.keyboard_window.set_on_key_inserted(move |ch| {
                let Some(state_rc) = state_weak.upgrade() else {
                    return;
                };
                let (tm_opt, tid) = {
                    let st = state_rc.borrow();
                    (st.thread_mgr.clone(), st.tf_client_id)
                };
                if let Some(tm) = tm_opt {
                    unsafe {
                        if let Ok(pdim) = tm.GetFocus() {
                            if let Ok(pic) = pdim.GetTop() {
                                let session: ITfEditSession = CTextEditSession {
                                    context: pic.clone(),
                                    state: state_rc.clone(),
                                    sink: comp_sink.clone(),
                                    action: EditAction::Commit(to_utf16(ch)),
                                    out_pt: Cell::new(POINT::default()),
                                }
                                .into();
                                let _ = pic.RequestEditSession(tid, &session, TF_ES_SYNC | TF_ES_READWRITE);
                            }
                        }
                    }
                }
            });
        }

        Ok(())
    }

    fn Deactivate(&self) -> Result<()> {
        self.deactivate_inner();
        Ok(())
    }
}

impl ITfThreadMgrEventSink_Impl for AROdiaTextService_Impl {
    fn OnInitDocumentMgr(&self, _pdim: Ref<ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnUninitDocumentMgr(&self, _pdim: Ref<ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnSetFocus(
        &self,
        pdimfocus: Ref<ITfDocumentMgr>,
        _pdimprevfocus: Ref<ITfDocumentMgr>,
    ) -> Result<()> {
        let should_clear = pdimfocus.as_ref().is_none() || is_non_text_or_dropdown_control(None);
        if should_clear {
            self.candidate_window.hide();
            let has_buf = !self.state.borrow().composing_buffer.is_empty();
            if has_buf {
                if let Some(dim) = pdimfocus.as_ref() {
                    if let Ok(pic) = unsafe { dim.GetTop() } {
                        self.cancel_composition(Some(&pic));
                    }
                }
            }
        }
        let mut st = self.state.borrow_mut();
        st.last_caret_pos = POINT::default();
        st.last_was_standalone_danda = false;
        Ok(())
    }

    fn OnPushContext(&self, _pic: Ref<ITfContext>) -> Result<()> {
        Ok(())
    }

    fn OnPopContext(&self, _pic: Ref<ITfContext>) -> Result<()> {
        Ok(())
    }
}

impl ITfKeyEventSink_Impl for AROdiaTextService_Impl {
    fn OnSetFocus(&self, fforeground: BOOL) -> Result<()> {
        if !fforeground.as_bool() || is_non_text_or_dropdown_control(None) {
            self.candidate_window.hide();
        }
        Ok(())
    }

    fn OnTestKeyDown(&self, pic: Ref<ITfContext>, wparam: WPARAM, _lparam: LPARAM) -> Result<BOOL> {
        let ctx = pic.as_ref();
        if is_non_text_or_dropdown_control(ctx) {
            if !self.state.borrow().composing_buffer.is_empty() {
                self.cancel_composition(ctx);
            }
            self.candidate_window.hide();
            return Ok(BOOL(0));
        }

        let kbd = get_keyboard_state();
        if is_modifier_combo(&kbd) {
            if !is_pure_modifier(wparam.0) && !self.state.borrow().composing_buffer.is_empty() {
                self.cancel_composition(ctx);
            }
            return Ok(BOOL(0));
        }

        let vk = wparam.0;
        if vk == VK_F1.0 as usize {
            return Ok(BOOL(1));
        }

        let composing = !self.state.borrow().composing_buffer.is_empty();
        if composing {
            if get_punctuation_char(vk, &kbd).is_some() {
                return Ok(BOOL(1));
            }
            let shift = (kbd[VK_SHIFT.0 as usize] & 0x80) != 0;
            if !shift
                && ((b'0' as usize..=b'9' as usize).contains(&vk)
                    || (VK_NUMPAD0.0 as usize..=VK_NUMPAD9.0 as usize).contains(&vk))
            {
                return Ok(BOOL(1));
            }
            if vk == VK_SPACE.0 as usize
                || vk == VK_RETURN.0 as usize
                || vk == VK_ESCAPE.0 as usize
                || vk == VK_BACK.0 as usize
                || vk == VK_LEFT.0 as usize
                || vk == VK_RIGHT.0 as usize
                || vk == VK_UP.0 as usize
                || vk == VK_DOWN.0 as usize
                || vk == VK_PRIOR.0 as usize
                || vk == VK_NEXT.0 as usize
            {
                return Ok(BOOL(1));
            }
        }

        let shift = (kbd[VK_SHIFT.0 as usize] & 0x80) != 0;
        if (vk == VK_OEM_PERIOD.0 as usize || vk == VK_DECIMAL.0 as usize) && !shift {
            return Ok(BOOL(1));
        }

        if (b'A' as usize..=b'Z' as usize).contains(&vk) {
            return Ok(BOOL(1));
        }

        Ok(BOOL(0))
    }

    fn OnKeyDown(&self, pic: Ref<ITfContext>, wparam: WPARAM, _lparam: LPARAM) -> Result<BOOL> {
        let Some(ctx) = pic.as_ref() else {
            return Ok(BOOL(0));
        };

        if is_non_text_or_dropdown_control(Some(ctx)) {
            if !self.state.borrow().composing_buffer.is_empty() {
                self.cancel_composition(Some(ctx));
            }
            self.candidate_window.hide();
            return Ok(BOOL(0));
        }

        let kbd = get_keyboard_state();
        if is_modifier_combo(&kbd) {
            if !is_pure_modifier(wparam.0) && !self.state.borrow().composing_buffer.is_empty() {
                self.cancel_composition(Some(ctx));
            }
            self.state.borrow_mut().last_was_standalone_danda = false;
            return Ok(BOOL(0));
        }

        let vk = wparam.0;
        if vk == VK_F1.0 as usize {
            self.state.borrow_mut().last_was_standalone_danda = false;
            let pt = self.get_caret_pos(Some(ctx));
            self.keyboard_window.toggle(pt.x, pt.y + 30);
            return Ok(BOOL(1));
        }

        let composing = !self.state.borrow().composing_buffer.is_empty();
        let shift = (kbd[VK_SHIFT.0 as usize] & 0x80) != 0;

        if composing {
            if let Some(punct) = get_punctuation_char(vk, &kbd) {
                let sel = self.candidate_window.get_selected();
                if punct == '.' {
                    let sfx = format!(" {} ", DANDA);
                    self.commit_candidate(sel, Some(ctx), &sfx);
                    self.state.borrow_mut().last_was_standalone_danda = true;
                } else {
                    let sfx = format!("{} ", punct);
                    self.commit_candidate(sel, Some(ctx), &sfx);
                    self.state.borrow_mut().last_was_standalone_danda = false;
                }
                return Ok(BOOL(1));
            }

            if !shift && ((b'1' as usize..=b'9' as usize).contains(&vk) || vk == b'0' as usize) {
                let slot = if vk == b'0' as usize { 0 } else { vk - b'0' as usize };
                if let Some(idx) = self.candidate_window.get_visible_slot_index(slot) {
                    self.commit_candidate(idx, Some(ctx), "");
                    self.state.borrow_mut().last_was_standalone_danda = false;
                    return Ok(BOOL(1));
                }
            }

            if vk == VK_SPACE.0 as usize {
                let sel = self.candidate_window.get_selected();
                self.commit_candidate(sel, Some(ctx), " ");
                self.state.borrow_mut().last_was_standalone_danda = false;
                return Ok(BOOL(1));
            }

            if vk == VK_RETURN.0 as usize {
                let sel = self.candidate_window.get_selected();
                self.commit_candidate(sel, Some(ctx), "");
                self.state.borrow_mut().last_was_standalone_danda = false;
                return Ok(BOOL(1));
            }

            if vk == VK_ESCAPE.0 as usize {
                self.cancel_composition(Some(ctx));
                self.state.borrow_mut().last_was_standalone_danda = false;
                return Ok(BOOL(1));
            }

            if vk == VK_RIGHT.0 as usize || vk == VK_DOWN.0 as usize {
                let sel = self.candidate_window.get_selected();
                let total = self.candidate_window.get_candidate_count();
                if total > 0 {
                    self.candidate_window.set_selected((sel + 1) % total);
                }
                return Ok(BOOL(1));
            }
            if vk == VK_LEFT.0 as usize || vk == VK_UP.0 as usize {
                let sel = self.candidate_window.get_selected();
                let total = self.candidate_window.get_candidate_count();
                if total > 0 {
                    self.candidate_window.set_selected((sel + total - 1) % total);
                }
                return Ok(BOOL(1));
            }
            if vk == VK_PRIOR.0 as usize {
                self.candidate_window.page_up();
                return Ok(BOOL(1));
            }
            if vk == VK_NEXT.0 as usize {
                self.candidate_window.page_down();
                return Ok(BOOL(1));
            }

            if vk == VK_BACK.0 as usize {
                let empty_after = {
                    let mut st = self.state.borrow_mut();
                    st.composing_buffer.pop();
                    st.last_was_standalone_danda = false;
                    st.composing_buffer.is_empty()
                };
                if empty_after {
                    self.cancel_composition(Some(ctx));
                } else {
                    self.update_composition(ctx);
                }
                return Ok(BOOL(1));
            }
        }

        if get_punctuation_char(vk, &kbd) == Some('.') {
            let was_danda = self.state.borrow().last_was_standalone_danda;
            if was_danda {
                let dd_text = format!("{} ", DOUBLE_DANDA);
                self.request_edit_session(
                    ctx,
                    EditAction::ReplacePrevDanda(to_utf16(&dd_text)),
                    TF_ES_SYNC | TF_ES_READWRITE,
                );
                self.state.borrow_mut().last_was_standalone_danda = false;
            } else {
                let d_text = format!("{} ", DANDA);
                self.request_edit_session(
                    ctx,
                    EditAction::Commit(to_utf16(&d_text)),
                    TF_ES_SYNC | TF_ES_READWRITE,
                );
                self.state.borrow_mut().last_was_standalone_danda = true;
            }
            return Ok(BOOL(1));
        }

        self.state.borrow_mut().last_was_standalone_danda = false;

        if (b'A' as usize..=b'Z' as usize).contains(&vk) {
            let ch = if shift {
                vk as u8 as char
            } else {
                (vk as u8 as char).to_ascii_lowercase()
            };
            self.state.borrow_mut().composing_buffer.push(ch);
            self.update_composition(ctx);
            return Ok(BOOL(1));
        }

        Ok(BOOL(0))
    }

    fn OnTestKeyUp(&self, _pic: Ref<ITfContext>, _wparam: WPARAM, _lparam: LPARAM) -> Result<BOOL> {
        Ok(BOOL(0))
    }

    fn OnKeyUp(&self, _pic: Ref<ITfContext>, _wparam: WPARAM, _lparam: LPARAM) -> Result<BOOL> {
        Ok(BOOL(0))
    }

    fn OnPreservedKey(&self, _pic: Ref<ITfContext>, _rguid: *const GUID) -> Result<BOOL> {
        Ok(BOOL(0))
    }
}

impl ITfCompositionSink_Impl for AROdiaTextService_Impl {
    fn OnCompositionTerminated(
        &self,
        _ecwrite: u32,
        pcomposition: Ref<ITfComposition>,
    ) -> Result<()> {
        if let Ok(mut st) = self.state.try_borrow_mut() {
            let matches = match (&st.composition, pcomposition.as_ref()) {
                (Some(cur), Some(term)) => cur.as_raw() == term.as_raw(),
                _ => false,
            };
            if matches {
                st.composition = None;
            }
            st.composing_buffer.clear();
            st.active_candidates.clear();
        }
        self.candidate_window.hide();
        Ok(())
    }
}

fn find_bundle_path() -> PathBuf {
    let mut buf = [0u16; 512];
    let hinst = HINSTANCE(DLL_HINSTANCE.load(Ordering::Relaxed) as *mut _);
    let len = unsafe { GetModuleFileNameW(Some(hinst.into()), &mut buf) } as usize;
    if len > 0 {
        let dll_str = String::from_utf16_lossy(&buf[..len]);
        let dll_path = PathBuf::from(dll_str);
        if let Some(base_dir) = dll_path.parent() {
            let p1 = base_dir.join("data").join("odia_bundle.bin");
            if p1.exists() {
                return p1;
            }
            let p2 = base_dir.join("..").join("data").join("odia_bundle.bin");
            if p2.exists() {
                return p2;
            }
        }
    }
    PathBuf::from("data/odia_bundle.bin")
}

fn get_keyboard_state() -> [u8; 256] {
    let mut kbd = [0u8; 256];
    unsafe {
        let _ = GetKeyboardState(&mut kbd);
    }
    kbd
}

fn is_modifier_combo(kbd: &[u8; 256]) -> bool {
    unsafe {
        let is_ctrl = (GetKeyState(VK_CONTROL.0 as i32) & -0x8000i16) != 0
            || (kbd[VK_CONTROL.0 as usize] & 0x80) != 0;
        let is_alt = (GetKeyState(VK_MENU.0 as i32) & -0x8000i16) != 0
            || (kbd[VK_MENU.0 as usize] & 0x80) != 0;
        let is_win = (GetKeyState(VK_LWIN.0 as i32) & -0x8000i16) != 0
            || (GetKeyState(VK_RWIN.0 as i32) & -0x8000i16) != 0;
        is_ctrl || is_alt || is_win
    }
}

fn is_pure_modifier(vk: usize) -> bool {
    vk == VK_CONTROL.0 as usize
        || vk == VK_LCONTROL.0 as usize
        || vk == VK_RCONTROL.0 as usize
        || vk == VK_MENU.0 as usize
        || vk == VK_LMENU.0 as usize
        || vk == VK_RMENU.0 as usize
        || vk == VK_LWIN.0 as usize
        || vk == VK_RWIN.0 as usize
}

fn get_punctuation_char(vk: usize, kbd: &[u8; 256]) -> Option<char> {
    let shift = (kbd[VK_SHIFT.0 as usize] & 0x80) != 0;
    if (vk == VK_OEM_PERIOD.0 as usize || vk == VK_DECIMAL.0 as usize) && !shift {
        return Some('.');
    }
    if vk == VK_OEM_COMMA.0 as usize && !shift {
        return Some(',');
    }
    if vk == VK_OEM_1.0 as usize {
        return Some(if shift { ':' } else { ';' });
    }
    if vk == VK_OEM_2.0 as usize && shift {
        return Some('?');
    }
    if vk == b'1' as usize && shift {
        return Some('!');
    }
    None
}

fn is_non_text_or_dropdown_control(pic: Option<&ITfContext>) -> bool {
    if let Some(ctx) = pic {
        if let Ok(status) = unsafe { ctx.GetStatus() } {
            if (status.dwDynamicFlags & TS_SD_READONLY) != 0 {
                return true;
            }
        }
    }

    unsafe {
        let h_fg = GetForegroundWindow();
        if h_fg.is_invalid() || h_fg.0.is_null() {
            return false;
        }
        let thread_id = GetWindowThreadProcessId(h_fg, None);
        let mut gti = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(thread_id, &mut gti).is_err() {
            return false;
        }

        if (gti.flags & (GUI_INMENUMODE | GUI_POPUPMENUMODE | GUI_SYSTEMMENUMODE)).0 != 0 {
            return true;
        }

        let focus = if !gti.hwndFocus.is_invalid() && !gti.hwndFocus.0.is_null() {
            gti.hwndFocus
        } else if !gti.hwndCaret.is_invalid() && !gti.hwndCaret.0.is_null() {
            gti.hwndCaret
        } else {
            return false;
        };

        let mut buf = [0u16; 256];
        let len = GetClassNameW(focus, &mut buf) as usize;
        if len == 0 {
            return false;
        }
        let cls = String::from_utf16_lossy(&buf[..len]).to_ascii_lowercase();

        if cls.contains("combolbox")
            || cls.contains("combobox")
            || cls.contains("listbox")
            || cls == "#32768"
            || cls.contains("dropdown")
            || cls.contains("button")
            || cls.contains("treeview")
            || cls.contains("listview")
            || cls.contains("tabcontrol")
            || cls.contains("scrollbar")
            || cls.contains("trackbar")
            || cls.contains("updown")
            || cls.contains("progress")
            || cls.contains("toolbar")
            || cls.contains("statusbar")
            || cls.contains("header")
            || cls.contains("static")
        {
            return true;
        }

        if cls.contains("edit") {
            let style = GetWindowLongPtrW(focus, GWL_STYLE);
            if (style as isize & ES_READONLY as isize) != 0 {
                return true;
            }
            if let Ok(parent) = GetParent(focus) {
                if !parent.is_invalid() && !parent.0.is_null() {
                    let mut dropped: usize = 0;
                    if SendMessageTimeoutW(
                        parent,
                        CB_GETDROPPEDSTATE,
                        WPARAM(0),
                        LPARAM(0),
                        SMTO_ABORTIFHUNG,
                        20,
                        Some(&mut dropped),
                    )
                    .0 != 0
                        && dropped != 0
                    {
                        return true;
                    }
                }
            }
        }
    }

    false
}

