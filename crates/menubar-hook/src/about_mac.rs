use std::sync::OnceLock;
use std::time::Instant;

use glassforge_common::graphics::{capture_blurred_desktop_bgra, GlassCanvas};
use glassforge_common::system::{open_shell_target, query_about_pc_info, AboutPcInfo};
use glassforge_common::taskbar::get_primary_monitor_info;
use glassforge_common::{GlassConfig, HOST_ACTION_OPEN_STUDIO};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{D2D1_ELLIPSE, D2D1_ROUNDED_RECT};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, IsWindowVisible, KillTimer,
    LoadCursorW, RegisterClassW, SetTimer, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE,
    SW_HIDE, SW_SHOW, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_TIMER, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::dispatch_host_action;

const ABOUT_CLASS: PCWSTR = w!("GlassForgeAboutMacWnd");
const TIMER_ABOUT_ANIM: usize = 611;
static CLASS_REG: OnceLock<()> = OnceLock::new();

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

struct AboutState {
    config: GlassConfig,
    dpi: f32,
    info: AboutPcInfo,
    screen_x: i32,
    screen_y: i32,
    win_w: i32,
    win_h: i32,
    hover_btn: i32, // 0 = close, 1 = More Info, 2 = GlassForge Studio
    anim_start: Instant,
    backdrop: Option<(u32, u32, Vec<u8>)>,
    canvas: Option<GlassCanvas>,
}

pub struct AboutMacWindow {
    pub hwnd: HWND,
    state_ptr: *mut AboutState,
}

impl AboutMacWindow {
    pub fn new(config: GlassConfig, dpi: f32) -> Option<Self> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            CLASS_REG.get_or_init(|| {
                let wc = WNDCLASSW {
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(about_wnd_proc),
                    hInstance: hinst,
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: ABOUT_CLASS,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
            });

            let win_w = s(386.0, dpi) as i32;
            let win_h = s(434.0, dpi) as i32;
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                ABOUT_CLASS,
                w!("About This Mac"),
                WS_POPUP,
                0,
                0,
                win_w,
                win_h,
                None,
                None,
                hinst,
                None,
            )
            .ok()?;

            let state_ptr = Box::into_raw(Box::new(AboutState {
                config,
                dpi,
                info: query_about_pc_info(),
                screen_x: 0,
                screen_y: 0,
                win_w,
                win_h,
                hover_btn: -1,
                anim_start: Instant::now(),
                backdrop: None,
                canvas: GlassCanvas::new().ok(),
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            Some(Self { hwnd, state_ptr })
        }
    }

    pub fn show(&self, config: GlassConfig) {
        unsafe {
            let st = &mut *self.state_ptr;
            st.config = config;
            st.info = query_about_pc_info();
            let mon = get_primary_monitor_info();
            let dpi = mon.dpi_scale.clamp(1.0, 2.5);
            st.dpi = dpi;
            let win_w = s(386.0, dpi) as i32;
            let win_h = s(434.0, dpi) as i32;
            let x = mon.full_rect.left + (mon.width - win_w) / 2;
            let y = mon.full_rect.top + (mon.height - win_h) / 2 - s(24.0, dpi) as i32;
            st.screen_x = x;
            st.screen_y = y;
            st.win_w = win_w;
            st.win_h = win_h;
            st.hover_btn = -1;
            st.backdrop = capture_blurred_desktop_bgra(x, y, win_w, win_h, config.blur_sigma.max(26), 1.15);
            st.anim_start = Instant::now();

            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, win_w, win_h, SWP_NOACTIVATE);
            render_about(self.hwnd, st, 0.08);
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            glassforge_common::system::force_foreground_window(self.hwnd);
            let _ = SetTimer(self.hwnd, TIMER_ABOUT_ANIM, 16, None);
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_ABOUT_ANIM);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    pub fn update_config(&self, config: GlassConfig) {
        unsafe {
            if !self.state_ptr.is_null() {
                let st = &mut *self.state_ptr;
                st.config = config;
                if IsWindowVisible(self.hwnd).as_bool() {
                    render_about(self.hwnd, st, 1.0);
                }
            }
        }
    }
}

impl Drop for AboutMacWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_invalid() {
                let _ = KillTimer(self.hwnd, TIMER_ABOUT_ANIM);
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

struct AboutZones {
    close_dot: D2D_RECT_F,
    btn_more: D2D_RECT_F,
    btn_studio: D2D_RECT_F,
}

fn about_zones(wf: f32, hf: f32, dpi: f32) -> AboutZones {
    let pad = s(14.0, dpi);
    let close_dot = D2D_RECT_F {
        left: pad + s(10.0, dpi),
        top: pad + s(10.0, dpi),
        right: pad + s(28.0, dpi),
        bottom: pad + s(28.0, dpi),
    };
    let bw = s(122.0, dpi);
    let bh = s(28.0, dpi);
    let gap = s(8.0, dpi);
    let y_btn = hf - pad - s(46.0, dpi);
    let start_x = (wf - (bw * 2.0 + gap)) * 0.5;
    let btn_more = D2D_RECT_F {
        left: start_x,
        top: y_btn,
        right: start_x + bw,
        bottom: y_btn + bh,
    };
    let btn_studio = D2D_RECT_F {
        left: btn_more.right + gap,
        top: y_btn,
        right: btn_more.right + gap + bw,
        bottom: y_btn + bh,
    };
    AboutZones {
        close_dot,
        btn_more,
        btn_studio,
    }
}

fn render_about(hwnd: HWND, st: &mut AboutState, anim_p: f32) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi;
    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let alpha_u8 = (ease * 255.0).round().clamp(16.0, 255.0) as u8;
    let slide_y = ((1.0 - ease) * -s(10.0, dpi)).round() as i32;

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
    let pad = s(14.0, dpi);
    let card_rc = D2D_RECT_F {
        left: pad,
        top: pad,
        right: wf - pad,
        bottom: hf - pad,
    };
    let is_dark = st.config.effective_is_dark();

    canvas.draw_tahoe_liquid_glass(
        card_rc,
        s(18.0, dpi),
        &st.config,
        bmp_opt.as_ref().map(|b| (b, full_rc)),
        if is_dark { 2.35 } else { 2.75 },
        true,
        dpi,
    );

    let z = about_zones(wf, hf, dpi);
    let (tr, tg, tb) = if is_dark { (0.95, 0.96, 0.98) } else { (0.10, 0.11, 0.14) };
    let (mr, mg, mb) = if is_dark { (0.68, 0.72, 0.78) } else { (0.38, 0.41, 0.47) };
    let (ar, ag, ab) = st.config.accent_rgb_f(false);

    unsafe {
        // Authentic macOS Traffic Lights (Red active, Yellow/Green muted like About This Mac)
        let tl_y = card_rc.top + s(18.0, dpi);
        let tl_r = s(6.0, dpi);
        for (idx, (r, g, b)) in [
            (1.0_f32, 0.37, 0.34),
            (0.62, 0.64, 0.68),
            (0.62, 0.64, 0.68),
        ]
        .iter()
        .enumerate()
        {
            let cx = card_rc.left + s(18.0, dpi) + idx as f32 * s(19.0, dpi);
            if let Ok(br) = canvas.solid_brush(*r, *g, *b, if idx == 0 { 0.98 } else { 0.45 }) {
                canvas.rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F { x: cx, y: tl_y },
                        radiusX: tl_r,
                        radiusY: tl_r,
                    },
                    &br,
                );
            }
        }

        // Sleek MacBook / Studio Display Emblem centered at top
        let disp_w = s(124.0, dpi);
        let disp_h = s(78.0, dpi);
        let disp_l = (wf - disp_w) * 0.5;
        let disp_t = card_rc.top + s(44.0, dpi);
        let bezel = D2D_RECT_F {
            left: disp_l,
            top: disp_t,
            right: disp_l + disp_w,
            bottom: disp_t + disp_h,
        };
        if let Ok(bez_b) = canvas.solid_brush(0.11, 0.13, 0.17, 0.96) {
            canvas.rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: bezel, radiusX: s(8.0, dpi), radiusY: s(8.0, dpi) },
                &bez_b,
            );
        }
        let scr_rc = D2D_RECT_F {
            left: bezel.left + s(4.0, dpi),
            top: bezel.top + s(4.0, dpi),
            right: bezel.right - s(4.0, dpi),
            bottom: bezel.bottom - s(5.0, dpi),
        };
        let wp_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 0.08, g: 0.39, b: 0.93, a: 1.0 } },
            D2D1_GRADIENT_STOP { position: 0.52, color: D2D1_COLOR_F { r: 0.62, g: 0.48, b: 0.84, a: 1.0 } },
            D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.98, g: 0.68, b: 0.46, a: 1.0 } },
        ];
        if let Ok(wp_g) = canvas.linear_gradient(
            D2D_POINT_2F { x: scr_rc.left, y: scr_rc.bottom },
            D2D_POINT_2F { x: scr_rc.right, y: scr_rc.top },
            &wp_stops,
        ) {
            canvas.rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: scr_rc, radiusX: s(4.5, dpi), radiusY: s(4.5, dpi) },
                &wp_g,
            );
        }
        // Aluminum MacBook base chin
        if let Ok(base_b) = canvas.solid_brush(0.76, 0.79, 0.84, 0.96) {
            canvas.rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: disp_l - s(16.0, dpi),
                        top: bezel.bottom,
                        right: disp_l + disp_w + s(16.0, dpi),
                        bottom: bezel.bottom + s(6.0, dpi),
                    },
                    radiusX: s(3.0, dpi),
                    radiusY: s(3.0, dpi),
                },
                &base_b,
            );
        }
    }

    if let (
        Ok(text_b),
        Ok(muted_b),
        Ok(accent_b),
        Ok(white_b),
        Ok(btn_bg),
        Ok(title_fmt),
        Ok(sub_fmt),
        Ok(k_fmt),
        Ok(v_fmt),
        Ok(btn_fmt),
    ) = (
        canvas.solid_brush(tr, tg, tb, 0.96),
        canvas.solid_brush(mr, mg, mb, 0.88),
        canvas.solid_brush(ar, ag, ab, 0.96),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.98),
        canvas.solid_brush(if is_dark { 1.0 } else { 0.0 }, if is_dark { 1.0 } else { 0.0 }, if is_dark { 1.0 } else { 0.0 }, if is_dark { 0.14 } else { 0.08 }),
        canvas.text_format(
            w!("Segoe UI Variable Display"),
            s(21.0, dpi),
            DWRITE_FONT_WEIGHT_BOLD,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(11.5, dpi),
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(11.5, dpi),
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_TEXT_ALIGNMENT_TRAILING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(11.5, dpi),
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(11.5, dpi),
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
    ) {
        let top_title = card_rc.top + s(142.0, dpi);
        canvas.draw_text(
            &st.info.computer_name,
            &title_fmt,
            D2D_RECT_F { left: card_rc.left + s(12.0, dpi), top: top_title, right: card_rc.right - s(12.0, dpi), bottom: top_title + s(28.0, dpi) },
            &text_b,
        );
        canvas.draw_text(
            "GlassForge macOS Edition",
            &sub_fmt,
            D2D_RECT_F { left: card_rc.left + s(12.0, dpi), top: top_title + s(26.0, dpi), right: card_rc.right - s(12.0, dpi), bottom: top_title + s(44.0, dpi) },
            &muted_b,
        );

        let rows = [
            ("Chip", st.info.cpu_name.as_str()),
            ("Memory", st.info.memory_gb.as_str()),
            ("Display", st.info.display_res.as_str()),
            ("User", st.info.username.as_str()),
            ("System", st.info.os_name.as_str()),
        ];
        let mut ry = top_title + s(60.0, dpi);
        let split_x = card_rc.left + s(92.0, dpi);
        for (k, v) in rows {
            canvas.draw_text(
                k,
                &k_fmt,
                D2D_RECT_F { left: card_rc.left + s(12.0, dpi), top: ry, right: split_x - s(8.0, dpi), bottom: ry + s(22.0, dpi) },
                &text_b,
            );
            canvas.draw_text(
                v,
                &v_fmt,
                D2D_RECT_F { left: split_x + s(2.0, dpi), top: ry, right: card_rc.right - s(14.0, dpi), bottom: ry + s(22.0, dpi) },
                &muted_b,
            );
            ry += s(24.0, dpi);
        }

        // Buttons: More Info... + GlassForge Studio
        for (id, rc, lbl, primary) in [
            (1, z.btn_more, "More Info…", false),
            (2, z.btn_studio, "GlassForge…", true),
        ] {
            let hovered = st.hover_btn == id;
            let fill = if primary || hovered { &accent_b } else { &btn_bg };
            let fg = if primary || hovered { &white_b } else { &text_b };
            unsafe {
                canvas.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: rc, radiusX: s(8.0, dpi), radiusY: s(8.0, dpi) },
                    fill,
                );
            }
            canvas.draw_text(lbl, &btn_fmt, rc, fg);
        }
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y + slide_y, alpha_u8);
}

fn hit(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

unsafe extern "system" fn about_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AboutState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_ABOUT_ANIM {
                let p = (st.anim_start.elapsed().as_secs_f32() / 0.16).clamp(0.0, 1.0);
                render_about(hwnd, st, p);
                if p >= 1.0 {
                    let _ = KillTimer(hwnd, TIMER_ABOUT_ANIM);
                }
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 as u16 == VK_ESCAPE.0 {
                let _ = KillTimer(hwnd, TIMER_ABOUT_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let z = about_zones(st.win_w as f32, st.win_h as f32, st.dpi);
            let hb = if hit(&z.close_dot, x, y) {
                0
            } else if hit(&z.btn_more, x, y) {
                1
            } else if hit(&z.btn_studio, x, y) {
                2
            } else {
                -1
            };
            if hb != st.hover_btn {
                st.hover_btn = hb;
                render_about(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let z = about_zones(st.win_w as f32, st.win_h as f32, st.dpi);
            if hit(&z.close_dot, x, y) {
                let _ = ShowWindow(hwnd, SW_HIDE);
            } else if hit(&z.btn_more, x, y) {
                let _ = ShowWindow(hwnd, SW_HIDE);
                open_shell_target("ms-settings:about");
            } else if hit(&z.btn_studio, x, y) {
                let _ = ShowWindow(hwnd, SW_HIDE);
                dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
