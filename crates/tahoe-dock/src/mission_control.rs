use std::sync::OnceLock;
use std::time::Instant;

use glassforge_common::graphics::{capture_blurred_desktop_bgra, GlassCanvas};
use glassforge_common::taskbar::{
    get_primary_monitor_info, get_window_title, is_normal_app_window,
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
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, EnumWindows, GetWindowLongPtrW, IsIconic,
    IsWindow, IsWindowVisible, KillTimer, LoadCursorW, RegisterClassW,
    SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA,
    HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE, SW_HIDE, SW_RESTORE, SW_SHOW, WM_KEYDOWN,
    WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP,
};

use crate::genie_anim::{capture_window_bitmap, CapturedWindow};

const MC_CLASS: PCWSTR = w!("GlassForgeMissionControlWnd");
const TIMER_MC_ANIM: usize = 751;
static CLASS_REG: OnceLock<()> = OnceLock::new();

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

struct McWindowCard {
    hwnd: isize,
    title: String,
    thumb: Option<CapturedWindow>,
}

struct McState {
    config: GlassConfig,
    dpi: f32,
    screen_x: i32,
    screen_y: i32,
    win_w: i32,
    win_h: i32,
    cards: Vec<McWindowCard>,
    hover_idx: i32,
    anim_start: Instant,
    backdrop: Option<(u32, u32, Vec<u8>)>,
    canvas: Option<GlassCanvas>,
}

pub struct MissionControlWindow {
    pub hwnd: HWND,
    state_ptr: *mut McState,
}

unsafe extern "system" fn enum_mc_windows(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let out = &mut *(lparam.0 as *mut Vec<(HWND, String)>);
    if out.len() >= 12 {
        return BOOL(0);
    }
    if is_normal_app_window(hwnd, true) {
        let mut title = get_window_title(hwnd);
        if title.len() > 28 {
            title.truncate(28);
        }
        if !title.is_empty() {
            out.push((hwnd, title));
        }
    }
    BOOL(1)
}

impl MissionControlWindow {
    pub fn new(config: GlassConfig, dpi: f32) -> Option<Self> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            CLASS_REG.get_or_init(|| {
                let wc = WNDCLASSW {
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(mc_wnd_proc),
                    hInstance: hinst,
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: MC_CLASS,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
            });

            let mon = get_primary_monitor_info();
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                MC_CLASS,
                w!("GlassForge Mission Control"),
                WS_POPUP,
                mon.full_rect.left,
                mon.full_rect.top,
                mon.width,
                mon.height,
                None,
                None,
                hinst,
                None,
            )
            .ok()?;

            let state_ptr = Box::into_raw(Box::new(McState {
                config,
                dpi,
                screen_x: mon.full_rect.left,
                screen_y: mon.full_rect.top,
                win_w: mon.width,
                win_h: mon.height,
                cards: Vec::new(),
                hover_idx: -1,
                anim_start: Instant::now(),
                backdrop: None,
                canvas: GlassCanvas::new().ok(),
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            Some(Self { hwnd, state_ptr })
        }
    }

    pub fn toggle(&self, config: GlassConfig) {
        unsafe {
            if IsWindowVisible(self.hwnd).as_bool() {
                self.hide();
                return;
            }
            let st = &mut *self.state_ptr;
            st.config = config;
            let mon = get_primary_monitor_info();
            st.dpi = mon.dpi_scale.clamp(1.0, 2.5);
            st.screen_x = mon.full_rect.left;
            st.screen_y = mon.full_rect.top;
            st.win_w = mon.width;
            st.win_h = mon.height;
            st.hover_idx = -1;

            // Capture backdrop + open window thumbnails before showing overlay
            st.backdrop = capture_blurred_desktop_bgra(
                st.screen_x,
                st.screen_y,
                st.win_w,
                st.win_h,
                38,
                1.12,
            );
            let mut wins = Vec::<(HWND, String)>::new();
            let _ = EnumWindows(
                Some(enum_mc_windows),
                LPARAM((&mut wins as *mut Vec<(HWND, String)>) as isize),
            );
            st.cards = wins
                .into_iter()
                .map(|(h, title)| {
                    let thumb = if IsIconic(h).as_bool() {
                        None
                    } else {
                        capture_window_bitmap(h, None)
                    };
                    McWindowCard {
                        hwnd: h.0 as isize,
                        title,
                        thumb,
                    }
                })
                .collect();

            st.anim_start = Instant::now();
            let _ = SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                st.screen_x,
                st.screen_y,
                st.win_w,
                st.win_h,
                SWP_NOACTIVATE,
            );
            render_mc(self.hwnd, st, 0.12);
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            glassforge_common::system::force_foreground_window(self.hwnd);
            let _ = SetTimer(self.hwnd, TIMER_MC_ANIM, 16, None);
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_MC_ANIM);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for MissionControlWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_invalid() {
                let _ = KillTimer(self.hwnd, TIMER_MC_ANIM);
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

fn compute_mc_grid(st: &McState) -> Vec<D2D_RECT_F> {
    let n = st.cards.len();
    if n == 0 {
        return Vec::new();
    }
    let dpi = st.dpi;
    let wf = st.win_w as f32;
    let hf = st.win_h as f32;
    let cols = if n <= 2 { n } else if n <= 6 { 3 } else { 4 };
    let rows = (n + cols - 1) / cols;
    let pad_x = (wf * 0.06).max(s(48.0, dpi));
    let top_y = s(124.0, dpi);
    let bot_y = hf - s(72.0, dpi);
    let gap = s(26.0, dpi);
    let cell_w = ((wf - pad_x * 2.0) - gap * (cols.saturating_sub(1) as f32)) / cols as f32;
    let cell_h = (((bot_y - top_y) - gap * (rows.saturating_sub(1) as f32)) / rows as f32)
        .min(cell_w * 0.68);

    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let r = i / cols;
        let c = i % cols;
        let row_count = if r + 1 == rows { n - r * cols } else { cols };
        let row_w = row_count as f32 * cell_w + (row_count.saturating_sub(1) as f32) * gap;
        let row_l = (wf - row_w) * 0.5;
        let x0 = row_l + c as f32 * (cell_w + gap);
        let y0 = top_y + r as f32 * (cell_h + gap);
        out.push(D2D_RECT_F {
            left: x0,
            top: y0,
            right: x0 + cell_w,
            bottom: y0 + cell_h - s(24.0, dpi),
        });
    }
    out
}

fn render_mc(hwnd: HWND, st: &mut McState, anim_p: f32) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi;
    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let alpha_u8 = (ease * 255.0).round().clamp(24.0, 255.0) as u8;
    let rects = compute_mc_grid(st);

    let Some(canvas) = st.canvas.as_mut() else {
        return;
    };
    if !canvas.begin_draw(w, h) {
        return;
    }

    let full_rc = D2D_RECT_F { left: 0.0, top: 0.0, right: wf, bottom: hf };
    if let Some((bw, bh, px)) = &st.backdrop {
        if let Some(bmp) = canvas.create_bitmap_from_bgra(*bw, *bh, px) {
            unsafe {
                canvas.rt.DrawBitmap(&bmp, Some(&full_rc), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            }
        }
    }
    if let Ok(veil) = canvas.solid_brush(0.05, 0.08, 0.14, 0.42) {
        unsafe {
            canvas.rt.FillRectangle(&full_rc, &veil);
        }
    }

    let (ar, ag, ab) = st.config.accent_rgb_f(false);
    if let (Ok(white_b), Ok(accent_b), Ok(bar_bg), Ok(pill_bg), Ok(rim_b), Ok(fmt)) = (
        canvas.solid_brush(1.0, 1.0, 1.0, 0.96),
        canvas.solid_brush(ar, ag, ab, 0.98),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.16),
        canvas.solid_brush(0.10, 0.13, 0.19, 0.80),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.45),
        canvas.text_format(w!("Segoe UI Variable Text"), s(12.5, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
    ) {
        // Top macOS Mission Control Spaces Bar (`Desktop 1` matching `04:23`)
        let bar_rc = D2D_RECT_F { left: 0.0, top: 0.0, right: wf, bottom: s(94.0, dpi) };
        unsafe {
            canvas.rt.FillRectangle(&bar_rc, &bar_bg);
        }
        let sp_w = s(124.0, dpi);
        let sp_h = s(58.0, dpi);
        let sp_rc = D2D_RECT_F {
            left: (wf - sp_w) * 0.5,
            top: s(12.0, dpi),
            right: (wf + sp_w) * 0.5,
            bottom: s(12.0, dpi) + sp_h,
        };
        if let Some((bw, bh, px)) = &st.backdrop {
            if let Some(bmp) = canvas.create_bitmap_from_bgra(*bw, *bh, px) {
                if let Some(_c) = canvas.push_rounded_clip(sp_rc, s(8.0, dpi)) {
                    unsafe {
                        canvas.rt.DrawBitmap(&bmp, Some(&sp_rc), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                    }
                    canvas.pop_clip();
                }
            }
        }
        unsafe {
            canvas.rt.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: sp_rc, radiusX: s(8.0, dpi), radiusY: s(8.0, dpi) },
                &white_b,
                1.8 * dpi,
                None,
            );
        }
        canvas.draw_text_shadowed(
            "Desktop 1",
            &fmt,
            D2D_RECT_F { left: sp_rc.left, top: sp_rc.bottom + s(2.0, dpi), right: sp_rc.right, bottom: bar_rc.bottom },
            &white_b,
            0.5,
            dpi,
        );

        // Exposed live window cards (`04:23`, `10:10`)
        for (i, (card, rc)) in st.cards.iter().zip(rects.iter()).enumerate() {
            let hovered = st.hover_idx == i as i32;
            let grow = if hovered { s(5.0, dpi) } else { 0.0 };
            let r = D2D_RECT_F {
                left: rc.left - grow,
                top: rc.top - grow,
                right: rc.right + grow,
                bottom: rc.bottom + grow,
            };
            let rad = s(12.0, dpi);
            canvas.draw_soft_shadow(r, rad, dpi, if hovered { 1.25 } else { 0.9 });

            if let Some(_c) = canvas.push_rounded_clip(r, rad) {
                if let Some(snap) = &card.thumb {
                    if let Some(bmp) = canvas.create_bitmap_from_bgra(
                        snap.width as u32,
                        snap.height as u32,
                        &snap.bgra,
                    ) {
                        unsafe {
                            canvas.rt.DrawBitmap(&bmp, Some(&r), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                        }
                    }
                } else {
                    canvas.draw_liquid_glass_panel(r, rad, &st.config, 1.9);
                    canvas.draw_text(&card.title, &fmt, r, &white_b);
                }
                canvas.pop_clip();
            }

            unsafe {
                canvas.rt.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: r, radiusX: rad, radiusY: rad },
                    if hovered { &accent_b } else { &rim_b },
                    if hovered { 3.0 * dpi } else { 1.2 },
                    None,
                );
            }

            let tw = ((card.title.len() as f32 * 7.2 + 24.0) * dpi)
                .clamp(s(86.0, dpi), (r.right - r.left).max(s(90.0, dpi)));
            let cx = (r.left + r.right) * 0.5;
            let lbl_rc = D2D_RECT_F {
                left: cx - tw * 0.5,
                top: r.bottom + s(8.0, dpi),
                right: cx + tw * 0.5,
                bottom: r.bottom + s(30.0, dpi),
            };
            unsafe {
                canvas.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: lbl_rc, radiusX: s(11.0, dpi), radiusY: s(11.0, dpi) },
                    if hovered { &accent_b } else { &pill_bg },
                );
            }
            canvas.draw_text(&card.title, &fmt, lbl_rc, &white_b);
        }

        if st.cards.is_empty() {
            canvas.draw_text_shadowed(
                "No open windows · Click anywhere to return to Desktop",
                &fmt,
                D2D_RECT_F { left: 0.0, top: hf * 0.45, right: wf, bottom: hf * 0.55 },
                &white_b,
                0.5,
                dpi,
            );
        }
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y, alpha_u8);
}

fn hit(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

unsafe extern "system" fn mc_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut McState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_MC_ANIM {
                let p = (st.anim_start.elapsed().as_secs_f32() / 0.18).clamp(0.0, 1.0);
                render_mc(hwnd, st, p);
                if p >= 1.0 {
                    let _ = KillTimer(hwnd, TIMER_MC_ANIM);
                }
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 as u16 == VK_ESCAPE.0 {
                let _ = KillTimer(hwnd, TIMER_MC_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let rects = compute_mc_grid(st);
            let hz = rects.iter().position(|r| hit(r, x, y)).map(|i| i as i32).unwrap_or(-1);
            if hz != st.hover_idx {
                st.hover_idx = hz;
                render_mc(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let rects = compute_mc_grid(st);
            let chosen = rects
                .iter()
                .position(|r| hit(r, x, y))
                .and_then(|i| st.cards.get(i))
                .map(|c| c.hwnd);
            let _ = KillTimer(hwnd, TIMER_MC_ANIM);
            let _ = ShowWindow(hwnd, SW_HIDE);
            if let Some(raw) = chosen {
                let target = HWND(raw as *mut _);
                if IsWindow(target).as_bool() {
                    if IsIconic(target).as_bool() {
                        let _ = ShowWindow(target, SW_RESTORE);
                    }
                    glassforge_common::system::force_foreground_window(target);
                }
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
