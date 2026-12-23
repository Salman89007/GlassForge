use std::sync::OnceLock;
use std::time::Instant;

use glassforge_common::graphics::{capture_blurred_desktop_bgra, GlassCanvas};
use glassforge_common::icons::draw_finder_squircle;
use glassforge_common::taskbar::get_primary_monitor_info;
use glassforge_common::GlassConfig;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT, VK_TAB};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, IsIconic, IsWindow,
    IsWindowVisible, KillTimer, LoadCursorW, RegisterClassW, SetTimer,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA,
    HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE, SW_HIDE, SW_RESTORE, SW_SHOW, WA_INACTIVE,
    WM_ACTIVATE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::apps::{build_dock_items, DockItem, DockItemKind, IconCache};

const SW_CLASS: PCWSTR = w!("GlassForgeAppSwitcherWnd");
const TIMER_SW_ANIM: usize = 761;
static CLASS_REG: OnceLock<()> = OnceLock::new();

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

struct SwitcherState {
    config: GlassConfig,
    dpi: f32,
    apps: Vec<DockItem>,
    selected: usize,
    screen_x: i32,
    screen_y: i32,
    win_w: i32,
    win_h: i32,
    anim_start: Instant,
    backdrop: Option<(u32, u32, Vec<u8>)>,
    canvas: Option<GlassCanvas>,
}

pub struct AppSwitcherWindow {
    pub hwnd: HWND,
    state_ptr: *mut SwitcherState,
}

impl AppSwitcherWindow {
    pub fn new(config: GlassConfig, dpi: f32) -> Option<Self> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            CLASS_REG.get_or_init(|| {
                let wc = WNDCLASSW {
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(sw_wnd_proc),
                    hInstance: hinst,
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: SW_CLASS,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
            });

            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                SW_CLASS,
                w!("GlassForge App Switcher"),
                WS_POPUP,
                0,
                0,
                540,
                148,
                None,
                None,
                hinst,
                None,
            )
            .ok()?;

            let state_ptr = Box::into_raw(Box::new(SwitcherState {
                config,
                dpi,
                apps: Vec::new(),
                selected: 0,
                screen_x: 0,
                screen_y: 0,
                win_w: 540,
                win_h: 148,
                anim_start: Instant::now(),
                backdrop: None,
                canvas: GlassCanvas::new().ok(),
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            Some(Self { hwnd, state_ptr })
        }
    }

    pub fn toggle_or_advance(&self, config: GlassConfig, cache: &mut IconCache) {
        unsafe {
            let st = &mut *self.state_ptr;
            if IsWindowVisible(self.hwnd).as_bool() {
                if !st.apps.is_empty() {
                    st.selected = (st.selected + 1) % st.apps.len();
                    render_switcher(self.hwnd, st, 1.0);
                }
                return;
            }
            st.config = config;
            let all = build_dock_items(cache, &config);
            st.apps = all
                .into_iter()
                .filter(|it| {
                    it.is_running
                        && matches!(
                            it.kind,
                            DockItemKind::PinnedApp | DockItemKind::RunningApp
                        )
                })
                .take(10)
                .collect();
            if st.apps.is_empty() {
                return;
            }
            st.selected = if st.apps.len() > 1 { 1 } else { 0 };

            let mon = get_primary_monitor_info();
            let dpi = mon.dpi_scale.clamp(1.0, 2.5);
            st.dpi = dpi;
            let slot_w = s(92.0, dpi);
            let pad = s(20.0, dpi);
            let win_w = ((st.apps.len() as f32 * slot_w + pad * 2.0 + s(24.0, dpi))
                .clamp(s(220.0, dpi), (mon.width - 48) as f32))
                .round() as i32;
            let win_h = s(156.0, dpi) as i32;
            let x = mon.full_rect.left + (mon.width - win_w) / 2;
            let y = mon.full_rect.top + (mon.height - win_h) / 2;
            st.screen_x = x;
            st.screen_y = y;
            st.win_w = win_w;
            st.win_h = win_h;
            st.backdrop = capture_blurred_desktop_bgra(x, y, win_w, win_h, 28, 1.18);
            st.anim_start = Instant::now();

            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, win_w, win_h, SWP_NOACTIVATE);
            render_switcher(self.hwnd, st, 0.14);
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            glassforge_common::system::force_foreground_window(self.hwnd);
            let _ = SetTimer(self.hwnd, TIMER_SW_ANIM, 16, None);
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_SW_ANIM);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for AppSwitcherWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_invalid() {
                let _ = KillTimer(self.hwnd, TIMER_SW_ANIM);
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

fn slot_rects(st: &SwitcherState) -> Vec<D2D_RECT_F> {
    let dpi = st.dpi;
    let n = st.apps.len();
    if n == 0 {
        return Vec::new();
    }
    let pad = s(22.0, dpi);
    let inner_w = (st.win_w as f32 - pad * 2.0).max(80.0);
    let cell_w = (inner_w / n as f32).min(s(92.0, dpi));
    let total_w = cell_w * n as f32;
    let start_x = (st.win_w as f32 - total_w) * 0.5;
    let top_y = s(24.0, dpi);
    let bot_y = st.win_h as f32 - s(24.0, dpi);

    (0..n)
        .map(|i| D2D_RECT_F {
            left: start_x + i as f32 * cell_w + s(3.0, dpi),
            top: top_y,
            right: start_x + (i + 1) as f32 * cell_w - s(3.0, dpi),
            bottom: bot_y,
        })
        .collect()
}

fn render_switcher(hwnd: HWND, st: &mut SwitcherState, anim_p: f32) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi;
    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let alpha_u8 = (ease * 255.0).round().clamp(24.0, 255.0) as u8;
    let rects = slot_rects(st);

    let Some(canvas) = st.canvas.as_mut() else {
        return;
    };
    if !canvas.begin_draw(w, h) {
        return;
    }

    let bmp_opt = st
        .backdrop
        .as_ref()
        .and_then(|(bw, bh, px)| canvas.create_bitmap_from_bgra(*bw, *bh, px));
    let full_rc = D2D_RECT_F { left: 0.0, top: 0.0, right: wf, bottom: hf };
    let pad = s(12.0, dpi);
    let pill = D2D_RECT_F { left: pad, top: pad, right: wf - pad, bottom: hf - pad };
    let is_dark = st.config.effective_is_dark();

    canvas.draw_tahoe_liquid_glass(
        pill,
        s(24.0, dpi),
        &st.config,
        bmp_opt.as_ref().map(|b| (b, full_rc)),
        if is_dark { 2.2 } else { 2.55 },
        true,
        dpi,
    );

    let (tr, tg, tb) = if is_dark { (0.96, 0.97, 0.99) } else { (0.10, 0.11, 0.14) };
    if let (Ok(text_b), Ok(sel_bg), Ok(sel_rim), Ok(fmt)) = (
        canvas.solid_brush(tr, tg, tb, 0.96),
        canvas.solid_brush(tr, tg, tb, if is_dark { 0.20 } else { 0.12 }),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.55),
        canvas.text_format(w!("Segoe UI Variable Text"), s(11.5, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
    ) {
        for (i, (app, r)) in st.apps.iter().zip(rects.iter()).enumerate() {
            let is_sel = i == st.selected;
            let ic_sz = s(58.0, dpi);
            let cx = (r.left + r.right) * 0.5;
            let ic_rc = D2D_RECT_F {
                left: cx - ic_sz * 0.5,
                top: r.top + s(8.0, dpi),
                right: cx + ic_sz * 0.5,
                bottom: r.top + s(8.0, dpi) + ic_sz,
            };
            if is_sel {
                let box_rc = D2D_RECT_F {
                    left: ic_rc.left - s(9.0, dpi),
                    top: ic_rc.top - s(7.0, dpi),
                    right: ic_rc.right + s(9.0, dpi),
                    bottom: ic_rc.bottom + s(7.0, dpi),
                };
                let rr = D2D1_ROUNDED_RECT { rect: box_rc, radiusX: s(15.0, dpi), radiusY: s(15.0, dpi) };
                unsafe {
                    canvas.rt.FillRoundedRectangle(&rr, &sel_bg);
                    canvas.rt.DrawRoundedRectangle(&rr, &sel_rim, 1.1, None);
                }
            }

            if app.id == "explorer" {
                draw_finder_squircle(canvas, ic_rc, ic_sz * 0.22, dpi);
            } else if let Some(px) = &app.icon_bgra {
                if let Some(bmp) = canvas.create_bitmap_from_bgra(app.icon_size, app.icon_size, px) {
                    unsafe {
                        canvas.rt.DrawBitmap(&bmp, Some(&ic_rc), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                    }
                }
            }

            if is_sel {
                canvas.draw_text(
                    &app.label,
                    &fmt,
                    D2D_RECT_F { left: r.left - s(8.0, dpi), top: ic_rc.bottom + s(11.0, dpi), right: r.right + s(8.0, dpi), bottom: r.bottom + s(4.0, dpi) },
                    &text_b,
                );
            }
        }
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y, alpha_u8);
}

fn activate_selected(st: &SwitcherState) {
    if let Some(app) = st.apps.get(st.selected) {
        if let Some(raw) = app.hwnd {
            let h = HWND(raw as *mut _);
            unsafe {
                if IsWindow(h).as_bool() {
                    if IsIconic(h).as_bool() {
                        let _ = ShowWindow(h, SW_RESTORE);
                    }
                    glassforge_common::system::force_foreground_window(h);
                }
            }
        }
    }
}

fn hit(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

unsafe extern "system" fn sw_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SwitcherState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_SW_ANIM {
                let p = (st.anim_start.elapsed().as_secs_f32() / 0.13).clamp(0.0, 1.0);
                render_switcher(hwnd, st, p);
                if p >= 1.0 {
                    let _ = KillTimer(hwnd, TIMER_SW_ANIM);
                }
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE && st.anim_start.elapsed().as_millis() > 260 {
                let _ = KillTimer(hwnd, TIMER_SW_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            if vk == VK_ESCAPE.0 {
                let _ = ShowWindow(hwnd, SW_HIDE);
            } else if vk == VK_RIGHT.0 || vk == VK_TAB.0 {
                if !st.apps.is_empty() {
                    st.selected = (st.selected + 1) % st.apps.len();
                    render_switcher(hwnd, st, 1.0);
                }
            } else if vk == VK_LEFT.0 {
                if !st.apps.is_empty() {
                    st.selected = if st.selected == 0 { st.apps.len() - 1 } else { st.selected - 1 };
                    render_switcher(hwnd, st, 1.0);
                }
            } else if vk == VK_RETURN.0 {
                let _ = ShowWindow(hwnd, SW_HIDE);
                activate_selected(st);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let rects = slot_rects(st);
            if let Some(i) = rects.iter().position(|r| hit(r, x, y)) {
                if i != st.selected {
                    st.selected = i;
                    render_switcher(hwnd, st, 1.0);
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let rects = slot_rects(st);
            if let Some(i) = rects.iter().position(|r| hit(r, x, y)) {
                st.selected = i;
                let _ = ShowWindow(hwnd, SW_HIDE);
                activate_selected(st);
            } else {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
