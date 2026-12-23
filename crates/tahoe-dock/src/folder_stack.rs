use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{Instant, SystemTime};

use glassforge_common::graphics::{capture_blurred_desktop_bgra, GlassCanvas};
use glassforge_common::icons::extract_shell_icon_bgra;
use glassforge_common::system::{open_shell_target, user_downloads_dir};
use glassforge_common::taskbar::get_primary_monitor_info;
use glassforge_common::{GlassConfig, STACK_VIEW_GRID, STACK_VIEW_LIST};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, IsWindowVisible, KillTimer,
    LoadCursorW, RegisterClassW, SetTimer, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE,
    SW_HIDE, SW_SHOW, WA_INACTIVE, WM_ACTIVATE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE,
    WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

const STACK_CLASS: PCWSTR = w!("GlassForgeStackWnd");
const TIMER_STACK_ANIM: usize = 711;
static CLASS_REG: OnceLock<()> = OnceLock::new();

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

struct StackFile {
    name: String,
    path: String,
    icon_bgra: Option<Vec<u8>>,
    is_open_finder: bool,
}

struct StackState {
    config: GlassConfig,
    dpi: f32,
    items: Vec<StackFile>,
    hover_idx: i32,
    screen_x: i32,
    screen_y: i32,
    win_w: i32,
    win_h: i32,
    anim_start: Instant,
    backdrop: Option<(u32, u32, Vec<u8>)>,
    canvas: Option<GlassCanvas>,
}

pub struct FolderStackPopup {
    pub hwnd: HWND,
    state_ptr: *mut StackState,
}

fn load_downloads_entries(max_items: usize) -> Vec<StackFile> {
    let mut raw: Vec<(SystemTime, String, PathBuf)> = Vec::new();
    if let Some(dir) = user_downloads_dir() {
        if let Ok(rd) = fs::read_dir(&dir) {
            for e in rd.flatten() {
                let p = e.path();
                let Some(name) = p.file_name().and_then(|s| s.to_str()) else {
                    continue;
                };
                if name.starts_with('.') || name.eq_ignore_ascii_case("desktop.ini") {
                    continue;
                }
                let modified = e
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH);
                raw.push((modified, name.to_string(), p));
            }
        }
    }
    raw.sort_by(|a, b| b.0.cmp(&a.0));

    let mut out = Vec::with_capacity(max_items + 1);
    for (_, name, path) in raw.into_iter().take(max_items) {
        let pstr = path.to_string_lossy().to_string();
        let icon_bgra = extract_shell_icon_bgra(&pstr, 48);
        out.push(StackFile {
            name,
            path: pstr,
            icon_bgra,
            is_open_finder: false,
        });
    }
    out.push(StackFile {
        name: "Open in Finder ↗".to_string(),
        path: "shell:Downloads".to_string(),
        icon_bgra: None,
        is_open_finder: true,
    });
    out
}

impl FolderStackPopup {
    pub fn new(config: GlassConfig, dpi: f32) -> Option<Self> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            CLASS_REG.get_or_init(|| {
                let wc = WNDCLASSW {
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(stack_wnd_proc),
                    hInstance: hinst,
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: STACK_CLASS,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
            });

            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                STACK_CLASS,
                w!("Downloads Stack"),
                WS_POPUP,
                0,
                0,
                340,
                420,
                None,
                None,
                hinst,
                None,
            )
            .ok()?;

            let state_ptr = Box::into_raw(Box::new(StackState {
                config,
                dpi,
                items: Vec::new(),
                hover_idx: -1,
                screen_x: 0,
                screen_y: 0,
                win_w: 340,
                win_h: 420,
                anim_start: Instant::now(),
                backdrop: None,
                canvas: GlassCanvas::new().ok(),
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            Some(Self { hwnd, state_ptr })
        }
    }

    pub fn toggle(&self, config: GlassConfig, anchor_x: i32, dock_top_y: i32) {
        unsafe {
            if IsWindowVisible(self.hwnd).as_bool() {
                self.hide();
                return;
            }
            let st = &mut *self.state_ptr;
            st.config = config;
            let mon = get_primary_monitor_info();
            let dpi = mon.dpi_scale.clamp(1.0, 2.5);
            st.dpi = dpi;

            let max_items = match config.downloads_stack_view {
                STACK_VIEW_GRID => 12,
                STACK_VIEW_LIST => 10,
                _ => 7, // Authentic macOS Curved Fan (`02:04`, `02:16`)
            };
            st.items = load_downloads_entries(max_items);
            st.hover_idx = -1;

            let (win_w, win_h) = match config.downloads_stack_view {
                STACK_VIEW_GRID => {
                    let rows = ((st.items.len() + 3) / 4).max(1) as f32;
                    (
                        s(416.0, dpi) as i32,
                        (s(76.0, dpi) + rows * s(84.0, dpi)).min(mon.height as f32 * 0.68) as i32,
                    )
                }
                STACK_VIEW_LIST => (
                    s(300.0, dpi) as i32,
                    (s(58.0, dpi) + st.items.len() as f32 * s(30.0, dpi))
                        .min(mon.height as f32 * 0.68) as i32,
                ),
                _ => (
                    s(392.0, dpi) as i32,
                    (s(36.0, dpi) + st.items.len() as f32 * s(56.0, dpi))
                        .min(mon.height as f32 * 0.72) as i32,
                ),
            };

            let x = match config.downloads_stack_view {
                STACK_VIEW_GRID | STACK_VIEW_LIST => {
                    (anchor_x - win_w / 2).clamp(mon.full_rect.left + 8, (mon.full_rect.right - win_w - 8).max(8))
                }
                // Fan anchors its bottom-right icon directly above the Downloads Dock slot so pills float cleanly to the left!
                _ => (anchor_x - win_w + s(58.0, dpi) as i32)
                    .clamp(mon.full_rect.left + 8, (mon.full_rect.right - win_w - 8).max(8)),
            };
            let y = (dock_top_y - win_h - s(6.0, dpi) as i32).max(mon.full_rect.top + s(34.0, dpi) as i32);

            st.screen_x = x;
            st.screen_y = y;
            st.win_w = win_w;
            st.win_h = win_h;
            st.backdrop =
                capture_blurred_desktop_bgra(x, y, win_w, win_h, config.blur_sigma.max(24), 1.16);
            st.anim_start = Instant::now();

            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, win_w, win_h, SWP_NOACTIVATE);
            render_stack(self.hwnd, st, 0.08);
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            glassforge_common::system::force_foreground_window(self.hwnd);
            let _ = SetTimer(self.hwnd, TIMER_STACK_ANIM, 16, None);
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_STACK_ANIM);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for FolderStackPopup {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_invalid() {
                let _ = KillTimer(self.hwnd, TIMER_STACK_ANIM);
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

fn compute_slot_rects(st: &StackState, ease: f32) -> Vec<(D2D_RECT_F, D2D_RECT_F)> {
    let dpi = st.dpi;
    let wf = st.win_w as f32;
    let hf = st.win_h as f32;
    let n = st.items.len();
    let mut out = Vec::with_capacity(n);

    match st.config.downloads_stack_view {
        STACK_VIEW_GRID => {
            let pad = s(14.0, dpi);
            let inner_w = wf - pad * 2.0 - s(24.0, dpi);
            let cell_w = inner_w / 4.0;
            let cell_h = s(82.0, dpi);
            for i in 0..n {
                let r = i / 4;
                let c = i % 4;
                let x0 = pad + s(12.0, dpi) + c as f32 * cell_w;
                let y0 = pad + s(38.0, dpi) + r as f32 * cell_h;
                let hit_r = D2D_RECT_F { left: x0, top: y0, right: x0 + cell_w - s(4.0, dpi), bottom: y0 + cell_h - s(4.0, dpi) };
                let ic_sz = s(44.0, dpi);
                let cx = (hit_r.left + hit_r.right) * 0.5;
                let ic_r = D2D_RECT_F { left: cx - ic_sz * 0.5, top: hit_r.top + s(6.0, dpi), right: cx + ic_sz * 0.5, bottom: hit_r.top + s(6.0, dpi) + ic_sz };
                out.push((hit_r, ic_r));
            }
        }
        STACK_VIEW_LIST => {
            let pad = s(14.0, dpi);
            let rh = s(29.0, dpi);
            for i in 0..n {
                let y0 = pad + s(34.0, dpi) + i as f32 * rh;
                let hit_r = D2D_RECT_F { left: pad + s(6.0, dpi), top: y0, right: wf - pad - s(6.0, dpi), bottom: y0 + rh - s(2.0, dpi) };
                let ic_sz = s(20.0, dpi);
                let ic_r = D2D_RECT_F { left: hit_r.left + s(8.0, dpi), top: (hit_r.top + hit_r.bottom - ic_sz) * 0.5, right: hit_r.left + s(8.0, dpi) + ic_sz, bottom: (hit_r.top + hit_r.bottom + ic_sz) * 0.5 };
                out.push((hit_r, ic_r));
            }
        }
        _ => {
            // Authentic macOS Curved Fan (`02:04`, `02:16`): items climb upward along a graceful parabolic curve!
            let base_x = wf - s(56.0, dpi);
            let base_y = hf - s(36.0, dpi);
            let ic_sz = s(46.0, dpi);
            for i in 0..n {
                let t = (i as f32) / (n.max(1) as f32);
                let rise = (i as f32) * s(54.0, dpi) * ease;
                // Gentle leftward arc curve matching video `02:04` & `02:16`
                let curve_left = (t * t) * s(46.0, dpi) * ease;
                let cx = base_x - curve_left;
                let cy = base_y - rise;
                let ic_r = D2D_RECT_F {
                    left: cx - ic_sz * 0.5,
                    top: cy - ic_sz * 0.5,
                    right: cx + ic_sz * 0.5,
                    bottom: cy + ic_sz * 0.5,
                };
                let hit_r = D2D_RECT_F {
                    left: s(12.0, dpi),
                    top: cy - ic_sz * 0.52,
                    right: ic_r.right + s(6.0, dpi),
                    bottom: cy + ic_sz * 0.52,
                };
                out.push((hit_r, ic_r));
            }
        }
    }
    out
}

fn render_stack(hwnd: HWND, st: &mut StackState, anim_p: f32) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi;
    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let alpha_u8 = (ease * 255.0).round().clamp(18.0, 255.0) as u8;

    let slots = compute_slot_rects(st, ease);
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
    let is_dark = st.config.effective_is_dark();
    let (tr, tg, tb) = if is_dark { (0.95, 0.96, 0.98) } else { (0.09, 0.10, 0.14) };
    let (ar, ag, ab) = st.config.accent_rgb_f(false);

    if let (
        Ok(text_b),
        Ok(white_b),
        Ok(accent_b),
        Ok(pill_bg),
        Ok(pill_rim),
        Ok(hdr_fmt),
        Ok(lbl_r_fmt),
        Ok(lbl_l_fmt),
        Ok(lbl_c_fmt),
    ) = (
        canvas.solid_brush(tr, tg, tb, 0.96),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.98),
        canvas.solid_brush(ar, ag, ab, 0.96),
        canvas.solid_brush(if is_dark { 0.14 } else { 0.14 }, if is_dark { 0.16 } else { 0.17 }, if is_dark { 0.21 } else { 0.22 }, 0.78),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.36),
        canvas.text_format(w!("Segoe UI Variable Display"), s(13.0, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(11.5, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(12.0, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(10.5, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
    ) {
        if st.config.downloads_stack_view == STACK_VIEW_GRID
            || st.config.downloads_stack_view == STACK_VIEW_LIST
        {
            let pad = s(14.0, dpi);
            let card = D2D_RECT_F { left: pad, top: pad, right: wf - pad, bottom: hf - pad };
            canvas.draw_tahoe_liquid_glass(
                card,
                s(18.0, dpi),
                &st.config,
                bmp_opt.as_ref().map(|b| (b, full_rc)),
                if is_dark { 2.2 } else { 2.65 },
                true,
                dpi,
            );
            canvas.draw_text(
                "Downloads",
                &hdr_fmt,
                D2D_RECT_F { left: card.left + s(14.0, dpi), top: card.top + s(8.0, dpi), right: card.right - s(14.0, dpi), bottom: card.top + s(28.0, dpi) },
                &text_b,
            );
        }

        for (idx, (item, (hit_r, ic_r))) in st.items.iter().zip(slots.iter()).enumerate() {
            let hovered = st.hover_idx == idx as i32;

            if st.config.downloads_stack_view == STACK_VIEW_GRID {
                if hovered {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT { rect: *hit_r, radiusX: s(10.0, dpi), radiusY: s(10.0, dpi) },
                            &accent_b,
                        );
                    }
                }
                draw_stack_icon(canvas, item, *ic_r, dpi, &accent_b, &white_b, &lbl_c_fmt);
                canvas.draw_text(
                    &item.name,
                    &lbl_c_fmt,
                    D2D_RECT_F { left: hit_r.left + s(3.0, dpi), top: ic_r.bottom + s(2.0, dpi), right: hit_r.right - s(3.0, dpi), bottom: hit_r.bottom },
                    if hovered { &white_b } else { &text_b },
                );
            } else if st.config.downloads_stack_view == STACK_VIEW_LIST {
                if hovered {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT { rect: *hit_r, radiusX: s(7.0, dpi), radiusY: s(7.0, dpi) },
                            &accent_b,
                        );
                    }
                }
                draw_stack_icon(canvas, item, *ic_r, dpi, &accent_b, &white_b, &lbl_c_fmt);
                canvas.draw_text(
                    &item.name,
                    &lbl_l_fmt,
                    D2D_RECT_F { left: ic_r.right + s(8.0, dpi), top: hit_r.top, right: hit_r.right - s(8.0, dpi), bottom: hit_r.bottom },
                    if hovered { &white_b } else { &text_b },
                );
            } else {
                // Authentic macOS Curved Fan (`02:04`, `02:16`)!
                // Frosted pill label floating cleanly to the left of each fanned file icon
                let disp_name = if item.name.chars().count() > 26 {
                    let mut t: String = item.name.chars().take(25).collect();
                    t.push('…');
                    t
                } else {
                    item.name.clone()
                };
                let lbl_w = ((disp_name.chars().count() as f32 * 6.8 + 22.0) * dpi)
                    .clamp(s(66.0, dpi), (ic_r.left - s(18.0, dpi)).max(s(80.0, dpi)));
                let pill_h = s(24.0, dpi);
                let cy = (ic_r.top + ic_r.bottom) * 0.5;
                let pill_rc = D2D_RECT_F {
                    left: (ic_r.left - s(10.0, dpi) - lbl_w).max(s(8.0, dpi)),
                    top: cy - pill_h * 0.5,
                    right: ic_r.left - s(10.0, dpi),
                    bottom: cy + pill_h * 0.5,
                };
                let pr = pill_h * 0.5;
                canvas.draw_soft_shadow(pill_rc, pr, dpi, 0.75);
                unsafe {
                    canvas.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: pill_rc, radiusX: pr, radiusY: pr },
                        if hovered { &accent_b } else { &pill_bg },
                    );
                    canvas.rt.DrawRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: pill_rc, radiusX: pr, radiusY: pr },
                        &pill_rim,
                        0.9,
                        None,
                    );
                }
                canvas.draw_text(
                    &disp_name,
                    &lbl_r_fmt,
                    D2D_RECT_F { left: pill_rc.left + s(10.0, dpi), top: pill_rc.top, right: pill_rc.right - s(10.0, dpi), bottom: pill_rc.bottom },
                    &white_b,
                );

                // Icon thumbnail card with subtle lift on hover
                let lift = if hovered { s(3.0, dpi) } else { 0.0 };
                let drawn_ic = D2D_RECT_F {
                    left: ic_r.left - lift,
                    top: ic_r.top - lift,
                    right: ic_r.right + lift,
                    bottom: ic_r.bottom + lift,
                };
                canvas.draw_soft_shadow(drawn_ic, s(10.0, dpi), dpi, if hovered { 1.0 } else { 0.7 });
                draw_stack_icon(canvas, item, drawn_ic, dpi, &accent_b, &white_b, &lbl_c_fmt);
            }
        }
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y, alpha_u8);
}

fn draw_stack_icon(
    canvas: &GlassCanvas,
    item: &StackFile,
    rc: D2D_RECT_F,
    dpi: f32,
    accent_b: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
    white_b: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
    c_fmt: &windows::Win32::Graphics::DirectWrite::IDWriteTextFormat,
) {
    if item.is_open_finder {
        let rr = D2D1_ROUNDED_RECT { rect: rc, radiusX: s(11.0, dpi), radiusY: s(11.0, dpi) };
        unsafe {
            canvas.rt.FillRoundedRectangle(&rr, accent_b);
        }
        canvas.draw_text("↗", c_fmt, rc, white_b);
        return;
    }
    if let Some(px) = &item.icon_bgra {
        if let Some(bmp) = canvas.create_bitmap_from_bgra(48, 48, px) {
            unsafe {
                canvas.rt.DrawBitmap(&bmp, Some(&rc), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
            }
            return;
        }
    }
    if let Ok(bg) = canvas.solid_brush(0.94, 0.96, 0.99, 0.94) {
        unsafe {
            canvas.rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: rc, radiusX: s(9.0, dpi), radiusY: s(9.0, dpi) },
                &bg,
            );
        }
    }
    canvas.draw_text("▤", c_fmt, rc, accent_b);
}

fn hit(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

unsafe extern "system" fn stack_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut StackState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_STACK_ANIM {
                let p = (st.anim_start.elapsed().as_secs_f32() / 0.19).clamp(0.0, 1.0);
                render_stack(hwnd, st, p);
                if p >= 1.0 {
                    let _ = KillTimer(hwnd, TIMER_STACK_ANIM);
                }
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE && st.anim_start.elapsed().as_millis() > 260 {
                let _ = KillTimer(hwnd, TIMER_STACK_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 as u16 == VK_ESCAPE.0 {
                let _ = KillTimer(hwnd, TIMER_STACK_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let slots = compute_slot_rects(st, 1.0);
            let hz = slots.iter().position(|(hr, _)| hit(hr, x, y)).map(|i| i as i32).unwrap_or(-1);
            if hz != st.hover_idx {
                st.hover_idx = hz;
                render_stack(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let slots = compute_slot_rects(st, 1.0);
            if let Some(idx) = slots.iter().position(|(hr, _)| hit(hr, x, y)) {
                if let Some(item) = st.items.get(idx) {
                    let target = item.path.clone();
                    let _ = KillTimer(hwnd, TIMER_STACK_ANIM);
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    open_shell_target(&target);
                    return LRESULT(0);
                }
            }
            let _ = KillTimer(hwnd, TIMER_STACK_ANIM);
            let _ = ShowWindow(hwnd, SW_HIDE);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
