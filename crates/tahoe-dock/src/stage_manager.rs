use std::sync::OnceLock;

use glassforge_common::graphics::GlassCanvas;
use glassforge_common::taskbar::{
    compute_tahoe_menubar_height, get_primary_monitor_info, get_window_title, is_normal_app_window,
};
use glassforge_common::GlassConfig;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{BOOL, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, EnumWindows, GetForegroundWindow,
    GetWindowLongPtrW, IsIconic, IsWindow, IsWindowVisible, KillTimer, LoadCursorW, RegisterClassW,
    SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow, CS_HREDRAW,
    CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE, SW_HIDE, SW_RESTORE,
    SW_SHOWNOACTIVATE, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::genie_anim::{capture_window_bitmap, CapturedWindow};

const SM_CLASS: PCWSTR = w!("GlassForgeStageManagerWnd");
const TIMER_SM_POLL: usize = 741;
static CLASS_REG: OnceLock<()> = OnceLock::new();

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

struct StageCard {
    hwnd: isize,
    title: String,
    thumb: Option<CapturedWindow>,
}

struct StageState {
    config: GlassConfig,
    dpi: f32,
    active: bool,
    cards: Vec<StageCard>,
    hover_idx: i32,
    screen_x: i32,
    screen_y: i32,
    win_w: i32,
    win_h: i32,
    canvas: Option<GlassCanvas>,
}

pub struct StageManagerOverlay {
    pub hwnd: HWND,
    state_ptr: *mut StageState,
}

unsafe extern "system" fn enum_bg_windows(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let out = &mut *(lparam.0 as *mut Vec<(HWND, String, bool)>);
    if out.len() >= 10 {
        return BOOL(0);
    }
    if is_normal_app_window(hwnd, false) {
        let fg = GetForegroundWindow();
        if hwnd != fg {
            let minimized = IsIconic(hwnd).as_bool();
            let mut title = get_window_title(hwnd);
            if title.len() > 22 {
                title.truncate(22);
            }
            if !title.is_empty() {
                out.push((hwnd, title, minimized));
            }
        }
    }
    BOOL(1)
}

fn collect_stage_cards() -> Vec<StageCard> {
    let mut wins = Vec::<(HWND, String, bool)>::new();
    unsafe {
        let _ = EnumWindows(
            Some(enum_bg_windows),
            LPARAM((&mut wins as *mut Vec<(HWND, String, bool)>) as isize),
        );
    }
    // Live unminimized windows first, then minimized background windows
    wins.sort_by_key(|(_, _, min)| *min);
    wins.into_iter()
        .take(4)
        .map(|(h, title, minimized)| {
            let thumb = if minimized { None } else { capture_window_bitmap(h, None) };
            StageCard {
                hwnd: h.0 as isize,
                title,
                thumb,
            }
        })
        .collect()
}

impl StageManagerOverlay {
    pub fn new(config: GlassConfig, dpi: f32) -> Option<Self> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            CLASS_REG.get_or_init(|| {
                let wc = WNDCLASSW {
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(sm_wnd_proc),
                    hInstance: hinst,
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: SM_CLASS,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
            });

            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                SM_CLASS,
                w!("GlassForge Stage Manager"),
                WS_POPUP,
                0,
                0,
                160,
                520,
                None,
                None,
                hinst,
                None,
            )
            .ok()?;

            let state_ptr = Box::into_raw(Box::new(StageState {
                config,
                dpi,
                active: false,
                cards: Vec::new(),
                hover_idx: -1,
                screen_x: 0,
                screen_y: 0,
                win_w: 160,
                win_h: 520,
                canvas: GlassCanvas::new().ok(),
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            Some(Self { hwnd, state_ptr })
        }
    }

    pub fn sync_config(&self, config: GlassConfig) {
        unsafe {
            let st = &mut *self.state_ptr;
            st.config = config;
            let want = config.applied != 0 && config.stage_manager_enabled != 0;
            if want && !st.active {
                st.active = true;
                self.refresh_now();
                let _ = SetTimer(self.hwnd, TIMER_SM_POLL, 1400, None);
            } else if !want && st.active {
                self.hide();
            } else if st.active {
                render_stage(self.hwnd, st);
            }
        }
    }

    pub fn refresh_now(&self) {
        unsafe {
            let st = &mut *self.state_ptr;
            if !st.active {
                return;
            }
            let mon = get_primary_monitor_info();
            let dpi = mon.dpi_scale.clamp(1.0, 2.5);
            st.dpi = dpi;
            st.cards = collect_stage_cards();
            if st.cards.is_empty() {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
                return;
            }
            let bar_h = compute_tahoe_menubar_height(dpi);
            let win_w = s(156.0, dpi) as i32;
            let card_step = s(106.0, dpi);
            let win_h = (s(24.0, dpi) + st.cards.len() as f32 * card_step)
                .min((mon.height - bar_h - s(120.0, dpi) as i32).max(200) as f32)
                as i32;
            let x = mon.full_rect.left + s(6.0, dpi) as i32;
            let y = mon.full_rect.top + bar_h + ((mon.height - bar_h - s(88.0, dpi) as i32 - win_h) / 2).max(16);
            st.screen_x = x;
            st.screen_y = y;
            st.win_w = win_w;
            st.win_h = win_h;
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, win_w, win_h, SWP_NOACTIVATE);
            render_stage(self.hwnd, st);
            if !IsWindowVisible(self.hwnd).as_bool() {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }
    }

    pub fn hide(&self) {
        unsafe {
            let st = &mut *self.state_ptr;
            st.active = false;
            st.cards.clear();
            let _ = KillTimer(self.hwnd, TIMER_SM_POLL);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for StageManagerOverlay {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_invalid() {
                let _ = KillTimer(self.hwnd, TIMER_SM_POLL);
                SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
                let _ = DestroyWindow(self.hwnd);
            }
            if !self.state_ptr.is_null() {
                drop(Box::from_raw(self.state_ptr));
                self.state_ptr = std::ptr::null_mut();
            }
        }
    }
}

fn card_rects(st: &StageState) -> Vec<D2D_RECT_F> {
    let dpi = st.dpi;
    let pad = s(10.0, dpi);
    let cw = st.win_w as f32 - pad * 2.0;
    let ch = s(86.0, dpi);
    let gap = s(16.0, dpi);
    let mut y = pad;
    let mut out = Vec::with_capacity(st.cards.len());
    for _ in 0..st.cards.len() {
        out.push(D2D_RECT_F {
            left: pad,
            top: y,
            right: pad + cw,
            bottom: y + ch,
        });
        y += ch + gap;
    }
    out
}

fn render_stage(hwnd: HWND, st: &mut StageState) {
    if st.cards.is_empty() {
        return;
    }
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let dpi = st.dpi;
    let rects = card_rects(st);

    let Some(canvas) = st.canvas.as_mut() else {
        return;
    };
    if !canvas.begin_draw(w, h) {
        return;
    }

    let (ar, ag, ab) = st.config.accent_rgb_f(false);
    if let (Ok(white_b), Ok(rim_b), Ok(accent_b), Ok(pill_bg), Ok(lbl_fmt)) = (
        canvas.solid_brush(1.0, 1.0, 1.0, 0.96),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.62),
        canvas.solid_brush(ar, ag, ab, 0.96),
        canvas.solid_brush(0.10, 0.12, 0.18, 0.78),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(10.2, dpi),
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
    ) {
        for (i, (card, rc)) in st.cards.iter().zip(rects.iter()).enumerate() {
            let hovered = st.hover_idx == i as i32;
            let shift = if hovered { s(5.0, dpi) } else { 0.0 };
            let r = D2D_RECT_F {
                left: rc.left + shift,
                top: rc.top - if hovered { s(2.0, dpi) } else { 0.0 },
                right: rc.right + shift,
                bottom: rc.bottom + if hovered { s(2.0, dpi) } else { 0.0 },
            };
            let rad = s(10.0, dpi);
            canvas.draw_soft_shadow(r, rad, dpi, if hovered { 1.1 } else { 0.85 });

            if let Some(_clip) = canvas.push_rounded_clip(r, rad) {
                if let Some(snap) = &card.thumb {
                    if let Some(bmp) =
                        canvas.create_bitmap_from_bgra(snap.width as u32, snap.height as u32, &snap.bgra)
                    {
                        unsafe {
                            canvas.rt.DrawBitmap(&bmp, Some(&r), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                        }
                    }
                } else {
                    canvas.draw_liquid_glass_panel(r, rad, &st.config, 1.8);
                }
                canvas.pop_clip();
            }

            // Crisp luminous border (accent highlight on hover!)
            unsafe {
                canvas.rt.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: r, radiusX: rad, radiusY: rad },
                    if hovered { &accent_b } else { &rim_b },
                    if hovered { 2.0 * dpi } else { 1.1 },
                    None,
                );
            }

            // Compact frosted app title pill along bottom edge
            let pill = D2D_RECT_F {
                left: r.left + s(8.0, dpi),
                top: r.bottom - s(20.0, dpi),
                right: r.right - s(8.0, dpi),
                bottom: r.bottom - s(4.0, dpi),
            };
            unsafe {
                canvas.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: pill, radiusX: s(8.0, dpi), radiusY: s(8.0, dpi) },
                    &pill_bg,
                );
            }
            canvas.draw_text(&card.title, &lbl_fmt, pill, &white_b);
        }
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y, 248);
}

fn hit(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

unsafe extern "system" fn sm_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut StageState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_SM_POLL && st.active {
                let mon = get_primary_monitor_info();
                let dpi = mon.dpi_scale.clamp(1.0, 2.5);
                st.dpi = dpi;
                st.cards = collect_stage_cards();
                if st.cards.is_empty() {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                } else {
                    let bar_h = compute_tahoe_menubar_height(dpi);
                    let win_w = s(156.0, dpi) as i32;
                    let win_h = (s(24.0, dpi) + st.cards.len() as f32 * s(106.0, dpi))
                        .min((mon.height - bar_h - s(120.0, dpi) as i32).max(200) as f32)
                        as i32;
                    st.win_w = win_w;
                    st.win_h = win_h;
                    st.screen_x = mon.full_rect.left + s(6.0, dpi) as i32;
                    st.screen_y = mon.full_rect.top
                        + bar_h
                        + ((mon.height - bar_h - s(88.0, dpi) as i32 - win_h) / 2).max(16);
                    let _ = SetWindowPos(hwnd, HWND_TOPMOST, st.screen_x, st.screen_y, win_w, win_h, SWP_NOACTIVATE);
                    render_stage(hwnd, st);
                    if !IsWindowVisible(hwnd).as_bool() {
                        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    }
                }
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let mut tme = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            let _ = TrackMouseEvent(&mut tme);
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let rects = card_rects(st);
            let hz = rects.iter().position(|r| hit(r, x, y)).map(|i| i as i32).unwrap_or(-1);
            if hz != st.hover_idx {
                st.hover_idx = hz;
                render_stage(hwnd, st);
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            if st.hover_idx != -1 {
                st.hover_idx = -1;
                render_stage(hwnd, st);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let rects = card_rects(st);
            if let Some(i) = rects.iter().position(|r| hit(r, x, y)) {
                if let Some(card) = st.cards.get(i) {
                    let target = HWND(card.hwnd as *mut _);
                    if IsWindow(target).as_bool() {
                        if IsIconic(target).as_bool() {
                            let _ = ShowWindow(target, SW_RESTORE);
                        }
                        let _ = SetForegroundWindow(target);
                    }
                }
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
