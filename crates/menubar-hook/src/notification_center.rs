use std::sync::OnceLock;
use std::time::Instant;

use glassforge_common::graphics::{capture_blurred_desktop_bgra, GlassCanvas};
use glassforge_common::icons::draw_sun_icon;
use glassforge_common::system::query_memory_usage;
use glassforge_common::taskbar::{compute_tahoe_menubar_height, get_primary_monitor_info};
use glassforge_common::{GlassConfig, HOST_ACTION_OPEN_STUDIO};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP,
    D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_LARGE, D2D1_ARC_SIZE_SMALL, D2D1_CAP_STYLE_ROUND,
    D2D1_ELLIPSE, D2D1_LINE_JOIN_ROUND, D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES,
    D2D1_SWEEP_DIRECTION_CLOCKWISE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_LIGHT, DWRITE_FONT_WEIGHT_MEDIUM,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, IsWindowVisible, KillTimer,
    LoadCursorW, RegisterClassW, SetTimer, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE,
    SW_HIDE, SW_SHOW, WA_INACTIVE, WM_ACTIVATE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE,
    WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::dispatch_host_action;
use crate::system_info::SystemSnapshot;

const NC_CLASS: PCWSTR = w!("GlassForgeNotificationWnd");
const TIMER_NC_ANIM: usize = 621;
const TIMER_NC_CLOCK: usize = 622;
static CLASS_REG: OnceLock<()> = OnceLock::new();

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

struct NotificationState {
    config: GlassConfig,
    snapshot: SystemSnapshot,
    dpi: f32,
    screen_x: i32,
    screen_y: i32,
    win_w: i32,
    win_h: i32,
    notifications_cleared: bool,
    hover_zone: i32, // 0 = Clear, 1 = Edit Widgets
    anim_start: Instant,
    backdrop: Option<(u32, u32, Vec<u8>)>,
    canvas: Option<GlassCanvas>,
}

pub struct NotificationCenterWindow {
    pub hwnd: HWND,
    state_ptr: *mut NotificationState,
}

impl NotificationCenterWindow {
    pub fn new(config: GlassConfig, snapshot: SystemSnapshot, dpi: f32) -> Option<Self> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            CLASS_REG.get_or_init(|| {
                let wc = WNDCLASSW {
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(nc_wnd_proc),
                    hInstance: hinst,
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: NC_CLASS,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
            });

            let win_w = s(360.0, dpi) as i32;
            let win_h = s(640.0, dpi) as i32;
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                NC_CLASS,
                w!("GlassForge Notification Center"),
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

            let state_ptr = Box::into_raw(Box::new(NotificationState {
                config,
                snapshot,
                dpi,
                screen_x: 0,
                screen_y: 0,
                win_w,
                win_h,
                notifications_cleared: false,
                hover_zone: -1,
                anim_start: Instant::now(),
                backdrop: None,
                canvas: GlassCanvas::new().ok(),
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            Some(Self { hwnd, state_ptr })
        }
    }

    pub fn toggle(&self, config: GlassConfig, snapshot: SystemSnapshot) {
        unsafe {
            if IsWindowVisible(self.hwnd).as_bool() {
                self.hide();
                return;
            }
            let st = &mut *self.state_ptr;
            st.config = config;
            st.snapshot = snapshot;
            let mon = get_primary_monitor_info();
            let dpi = mon.dpi_scale.clamp(1.0, 2.5);
            st.dpi = dpi;
            let bar_h = compute_tahoe_menubar_height(dpi);
            let win_w = s(364.0, dpi) as i32;
            let max_h = (mon.height - bar_h - s(24.0, dpi) as i32).clamp(480, s(690.0, dpi) as i32);
            let x = (mon.full_rect.right - win_w - s(4.0, dpi) as i32).max(4);
            let y = mon.full_rect.top + bar_h + s(4.0, dpi) as i32;
            st.screen_x = x;
            st.screen_y = y;
            st.win_w = win_w;
            st.win_h = max_h;
            st.hover_zone = -1;
            st.backdrop =
                capture_blurred_desktop_bgra(x, y, win_w, max_h, config.blur_sigma.max(26), 1.18);
            st.anim_start = Instant::now();

            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, win_w, max_h, SWP_NOACTIVATE);
            render_nc(self.hwnd, st, 0.08);
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            glassforge_common::system::force_foreground_window(self.hwnd);
            let _ = SetTimer(self.hwnd, TIMER_NC_ANIM, 16, None);
            let _ = SetTimer(self.hwnd, TIMER_NC_CLOCK, 1000, None);
        }
    }

    pub fn update(&self, config: GlassConfig, snapshot: SystemSnapshot) {
        unsafe {
            if !self.state_ptr.is_null() {
                let st = &mut *self.state_ptr;
                st.config = config;
                st.snapshot = snapshot;
                if IsWindowVisible(self.hwnd).as_bool() {
                    render_nc(self.hwnd, st, 1.0);
                }
            }
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_NC_ANIM);
            let _ = KillTimer(self.hwnd, TIMER_NC_CLOCK);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for NotificationCenterWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_invalid() {
                let _ = KillTimer(self.hwnd, TIMER_NC_ANIM);
                let _ = KillTimer(self.hwnd, TIMER_NC_CLOCK);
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

struct NcLayout {
    notif_card: Option<D2D_RECT_F>,
    clear_pill: Option<D2D_RECT_F>,
    weather_card: D2D_RECT_F,
    batteries_card: D2D_RECT_F,
    cal_card: D2D_RECT_F,
    clock_card: D2D_RECT_F,
    edit_pill: D2D_RECT_F,
}

fn compute_nc_layout(st: &NotificationState) -> NcLayout {
    let dpi = st.dpi;
    let wf = st.win_w as f32;
    let pad = s(12.0, dpi);
    let gap = s(12.0, dpi);
    let card_w = wf - pad * 2.0;
    let mut y = pad;

    let (notif_card, clear_pill) = if !st.notifications_cleared {
        let nc = D2D_RECT_F {
            left: pad,
            top: y,
            right: pad + card_w,
            bottom: y + s(74.0, dpi),
        };
        y = nc.bottom + s(8.0, dpi);
        let cw = s(68.0, dpi);
        let cp = D2D_RECT_F {
            left: (wf - cw) * 0.5,
            top: y,
            right: (wf + cw) * 0.5,
            bottom: y + s(24.0, dpi),
        };
        y = cp.bottom + gap;
        (Some(nc), Some(cp))
    } else {
        (None, None)
    };

    // Weather 2x1 Widget (matching video `01:44`)
    let weather_card = D2D_RECT_F {
        left: pad,
        top: y,
        right: pad + card_w,
        bottom: y + s(142.0, dpi),
    };
    y = weather_card.bottom + gap;

    // Batteries & System Health 4-ring 2x1 Widget (matching video `01:44`)
    let batteries_card = D2D_RECT_F {
        left: pad,
        top: y,
        right: pad + card_w,
        bottom: y + s(134.0, dpi),
    };
    y = batteries_card.bottom + gap;

    // Calendar 1x1 + Analog Clock 1x1 row (matching video `01:48`)
    let half_w = (card_w - gap) * 0.5;
    let sq_h = s(148.0, dpi).min((st.win_h as f32 - y - s(52.0, dpi)).max(s(122.0, dpi)));
    let cal_card = D2D_RECT_F {
        left: pad,
        top: y,
        right: pad + half_w,
        bottom: y + sq_h,
    };
    let clock_card = D2D_RECT_F {
        left: pad + half_w + gap,
        top: y,
        right: pad + card_w,
        bottom: y + sq_h,
    };
    y = cal_card.bottom + s(12.0, dpi);

    let ew = s(126.0, dpi);
    let edit_pill = D2D_RECT_F {
        left: (wf - ew) * 0.5,
        top: y,
        right: (wf + ew) * 0.5,
        bottom: y + s(28.0, dpi),
    };

    NcLayout {
        notif_card,
        clear_pill,
        weather_card,
        batteries_card,
        cal_card,
        clock_card,
        edit_pill,
    }
}

fn draw_ring_gauge(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    rad: f32,
    pct: u8,
    track_b: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
    ring_b: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
    stroke_w: f32,
) {
    let props = D2D1_STROKE_STYLE_PROPERTIES {
        startCap: D2D1_CAP_STYLE_ROUND,
        endCap: D2D1_CAP_STYLE_ROUND,
        lineJoin: D2D1_LINE_JOIN_ROUND,
        ..Default::default()
    };
    let style = unsafe { canvas.d2d_factory.CreateStrokeStyle(&props, None).ok() };

    unsafe {
        canvas.rt.DrawEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: cx, y: cy },
                radiusX: rad,
                radiusY: rad,
            },
            track_b,
            stroke_w,
            None,
        );
        let frac = (pct.min(100) as f32 / 100.0).clamp(0.03, 0.999);
        let sweep = frac * std::f32::consts::TAU;
        let start_ang = -std::f32::consts::FRAC_PI_2;
        let end_ang = start_ang + sweep;
        let p0 = D2D_POINT_2F {
            x: cx + rad * start_ang.cos(),
            y: cy + rad * start_ang.sin(),
        };
        let p1 = D2D_POINT_2F {
            x: cx + rad * end_ang.cos(),
            y: cy + rad * end_ang.sin(),
        };
        if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = path.Open() {
                sink.BeginFigure(p0, D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: p1,
                    size: D2D_SIZE_F {
                        width: rad,
                        height: rad,
                    },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: if sweep > std::f32::consts::PI {
                        D2D1_ARC_SIZE_LARGE
                    } else {
                        D2D1_ARC_SIZE_SMALL
                    },
                });
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                let _ = sink.Close();
                canvas.rt.DrawGeometry(&path, ring_b, stroke_w, style.as_ref());
            }
        }
    }
}

fn render_nc(hwnd: HWND, st: &mut NotificationState, anim_p: f32) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi;
    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let slide_x = ((1.0 - ease) * s(340.0, dpi)).round() as i32;
    let alpha_u8 = (ease * 255.0).round().clamp(18.0, 255.0) as u8;

    let lay = compute_nc_layout(st);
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
    let full_rc = D2D_RECT_F {
        left: 0.0,
        top: 0.0,
        right: wf,
        bottom: hf,
    };

    let is_dark = st.config.effective_is_dark();
    let (tr, tg, tb) = if is_dark { (0.96, 0.97, 0.99) } else { (0.10, 0.11, 0.14) };
    let (mr, mg, mb) = if is_dark { (0.72, 0.76, 0.82) } else { (0.36, 0.40, 0.46) };
    let (ar, ag, ab) = st.config.accent_rgb_f(false);
    let local_time = unsafe { GetLocalTime() };
    let (ram_pct, _, _) = query_memory_usage();

    if let (
        Ok(text_b),
        Ok(muted_b),
        Ok(white_b),
        Ok(white_soft),
        Ok(accent_b),
        Ok(green_b),
        Ok(red_b),
        Ok(orange_b),
        Ok(track_b),
        Ok(title_fmt),
        Ok(sub_fmt),
        Ok(big_fmt),
        Ok(center_fmt),
        Ok(small_c_fmt),
        Ok(right_fmt),
    ) = (
        canvas.solid_brush(tr, tg, tb, 0.96),
        canvas.solid_brush(mr, mg, mb, 0.86),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.98),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.78),
        canvas.solid_brush(ar, ag, ab, 0.96),
        canvas.solid_brush(0.19, 0.82, 0.35, 0.96), // macOS #30D158 Battery Green
        canvas.solid_brush(1.0, 0.23, 0.19, 0.96),  // macOS #FF3B30 Calendar Red
        canvas.solid_brush(1.0, 0.58, 0.0, 0.98),   // macOS Clock Orange second hand
        canvas.solid_brush(tr, tg, tb, if is_dark { 0.16 } else { 0.11 }),
        canvas.text_format(w!("Segoe UI Variable Display"), s(13.0, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(11.0, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Display"), s(36.0, dpi), DWRITE_FONT_WEIGHT_LIGHT, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(11.5, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(10.0, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(10.5, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
    ) {
        // 1. Top Notification Card + Clear Pill (matching `01:40`, `01:44`)
        if let (Some(nc), Some(cp)) = (lay.notif_card, lay.clear_pill) {
            canvas.draw_tahoe_liquid_glass(
                nc,
                s(18.0, dpi),
                &st.config,
                bmp_opt.as_ref().map(|b| (b, full_rc)),
                if is_dark { 2.15 } else { 2.55 },
                true,
                dpi,
            );
            // App squircle icon badge
            let ic = D2D_RECT_F {
                left: nc.left + s(13.0, dpi),
                top: nc.top + s(18.0, dpi),
                right: nc.left + s(51.0, dpi),
                bottom: nc.top + s(56.0, dpi),
            };
            unsafe {
                canvas.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: ic, radiusX: s(10.0, dpi), radiusY: s(10.0, dpi) },
                    &accent_b,
                );
            }
            canvas.draw_text("✦", &center_fmt, ic, &white_b);
            canvas.draw_text(
                "GlassForge macOS",
                &title_fmt,
                D2D_RECT_F { left: ic.right + s(10.0, dpi), top: nc.top + s(12.0, dpi), right: nc.right - s(62.0, dpi), bottom: nc.top + s(30.0, dpi) },
                &text_b,
            );
            canvas.draw_text(
                "now",
                &right_fmt,
                D2D_RECT_F { left: nc.right - s(60.0, dpi), top: nc.top + s(12.0, dpi), right: nc.right - s(14.0, dpi), bottom: nc.top + s(30.0, dpi) },
                &muted_b,
            );
            let sub_line = format!(
                "Desktop active · {} · Volume {}%",
                st.config.palette().label,
                st.snapshot.volume_pct
            );
            canvas.draw_text(
                &sub_line,
                &sub_fmt,
                D2D_RECT_F { left: ic.right + s(10.0, dpi), top: nc.top + s(32.0, dpi), right: nc.right - s(14.0, dpi), bottom: nc.top + s(58.0, dpi) },
                &muted_b,
            );

            // Centered "Clear" frosted pill
            let cr = (cp.bottom - cp.top) * 0.5;
            canvas.draw_tahoe_liquid_glass(
                cp,
                cr,
                &st.config,
                bmp_opt.as_ref().map(|b| (b, full_rc)),
                if st.hover_zone == 0 { 2.8 } else { 2.1 },
                true,
                dpi,
            );
            canvas.draw_text("Clear", &center_fmt, cp, &text_b);
        }

        // 2. Weather 2x1 Widget (exact macOS atmospheric gradient card from `01:44`)
        let wc = lay.weather_card;
        let wr = s(22.0, dpi);
        canvas.draw_soft_shadow(wc, wr, dpi, 1.0);
        let is_night = local_time.wHour >= 19 || local_time.wHour < 6;
        let w_stops = if is_night {
            [
                D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 0.10, g: 0.15, b: 0.29, a: 0.96 } },
                D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.20, g: 0.27, b: 0.43, a: 0.95 } },
            ]
        } else {
            [
                D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 0.19, g: 0.46, b: 0.80, a: 0.96 } },
                D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.38, g: 0.61, b: 0.86, a: 0.95 } },
            ]
        };
        if let Ok(wg) = canvas.vertical_gradient(wc.top, wc.bottom, &w_stops) {
            unsafe {
                canvas.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: wc, radiusX: wr, radiusY: wr },
                    &wg,
                );
            }
        }
        if let Ok(wrim) = canvas.solid_brush(1.0, 1.0, 1.0, 0.38) {
            unsafe {
                canvas.rt.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: wc, radiusX: wr, radiusY: wr },
                    &wrim,
                    1.1,
                    None,
                );
            }
        }
        canvas.draw_text(
            "Local Weather",
            &title_fmt,
            D2D_RECT_F { left: wc.left + s(16.0, dpi), top: wc.top + s(12.0, dpi), right: wc.left + s(180.0, dpi), bottom: wc.top + s(30.0, dpi) },
            &white_b,
        );
        canvas.draw_text(
            if is_night { "64°" } else { "72°" },
            &big_fmt,
            D2D_RECT_F { left: wc.left + s(15.0, dpi), top: wc.top + s(28.0, dpi), right: wc.left + s(120.0, dpi), bottom: wc.top + s(74.0, dpi) },
            &white_b,
        );
        draw_sun_icon(canvas, wc.right - s(30.0, dpi), wc.top + s(28.0, dpi), s(20.0, dpi), &white_b, 1.5 * dpi);
        canvas.draw_text(
            if is_night { "Clear Night" } else { "Mostly Clear" },
            &right_fmt,
            D2D_RECT_F { left: wc.right - s(130.0, dpi), top: wc.top + s(40.0, dpi), right: wc.right - s(16.0, dpi), bottom: wc.top + s(56.0, dpi) },
            &white_b,
        );
        canvas.draw_text(
            "H:75°  L:59°",
            &right_fmt,
            D2D_RECT_F { left: wc.right - s(130.0, dpi), top: wc.top + s(55.0, dpi), right: wc.right - s(16.0, dpi), bottom: wc.top + s(71.0, dpi) },
            &white_soft,
        );
        // 6-hour forecast strip along bottom of Weather card (matching video `01:44`)
        let col_w = (wc.right - wc.left - s(24.0, dpi)) / 6.0;
        let base_hr = local_time.wHour as i32;
        let temps = [72, 73, 74, 72, 70, 67];
        for i in 0..6 {
            let hr = (base_hr + i) % 24;
            let h12 = if hr == 0 { 12 } else if hr > 12 { hr - 12 } else { hr };
            let suf = if hr >= 12 { "PM" } else { "AM" };
            let hl = format!("{}{}", h12, suf);
            let tl = format!("{}°", temps[i as usize]);
            let x0 = wc.left + s(12.0, dpi) + i as f32 * col_w;
            canvas.draw_text(&hl, &small_c_fmt, D2D_RECT_F { left: x0, top: wc.bottom - s(54.0, dpi), right: x0 + col_w, bottom: wc.bottom - s(38.0, dpi) }, &white_soft);
            draw_sun_icon(canvas, x0 + col_w * 0.5, wc.bottom - s(30.0, dpi), s(12.0, dpi), &white_b, 1.15 * dpi);
            canvas.draw_text(&tl, &small_c_fmt, D2D_RECT_F { left: x0, top: wc.bottom - s(20.0, dpi), right: x0 + col_w, bottom: wc.bottom - s(5.0, dpi) }, &white_b);
        }

        // 3. Batteries & System Rings 2x1 Widget (4 circular macOS green rings matching `01:44`)
        let bc = lay.batteries_card;
        canvas.draw_tahoe_liquid_glass(
            bc,
            s(22.0, dpi),
            &st.config,
            bmp_opt.as_ref().map(|b| (b, full_rc)),
            if is_dark { 2.2 } else { 2.65 },
            true,
            dpi,
        );
        canvas.draw_text(
            "Batteries & System",
            &title_fmt,
            D2D_RECT_F { left: bc.left + s(16.0, dpi), top: bc.top + s(10.0, dpi), right: bc.right - s(16.0, dpi), bottom: bc.top + s(28.0, dpi) },
            &text_b,
        );
        let bat_pct = st.snapshot.battery_percent.unwrap_or(100);
        let gauges = [
            (bat_pct, "Power", "⚡"),
            (st.snapshot.volume_pct.min(100) as u8, "Audio", "♫"),
            (st.snapshot.brightness_pct.min(100) as u8, "Display", "☀"),
            (ram_pct, "Memory", "◈"),
        ];
        let g_col = (bc.right - bc.left - s(24.0, dpi)) / 4.0;
        let g_rad = s(22.0, dpi);
        let g_cy = bc.top + s(64.0, dpi);
        for (i, (pct, lbl, sym)) in gauges.iter().enumerate() {
            let gcx = bc.left + s(12.0, dpi) + (i as f32 + 0.5) * g_col;
            draw_ring_gauge(canvas, gcx, g_cy, g_rad, *pct, &track_b, &green_b, s(4.8, dpi));
            canvas.draw_text(
                sym,
                &center_fmt,
                D2D_RECT_F { left: gcx - g_rad, top: g_cy - g_rad, right: gcx + g_rad, bottom: g_cy + g_rad },
                &text_b,
            );
            let p_str = format!("{}%", pct);
            canvas.draw_text(
                &p_str,
                &center_fmt,
                D2D_RECT_F { left: gcx - g_col * 0.5, top: g_cy + g_rad + s(4.0, dpi), right: gcx + g_col * 0.5, bottom: g_cy + g_rad + s(20.0, dpi) },
                &text_b,
            );
            canvas.draw_text(
                lbl,
                &small_c_fmt,
                D2D_RECT_F { left: gcx - g_col * 0.5, top: g_cy + g_rad + s(19.0, dpi), right: gcx + g_col * 0.5, bottom: g_cy + g_rad + s(34.0, dpi) },
                &muted_b,
            );
        }

        // 4A. Left 1x1 Calendar Widget
        let cal = lay.cal_card;
        canvas.draw_tahoe_liquid_glass(
            cal,
            s(22.0, dpi),
            &st.config,
            bmp_opt.as_ref().map(|b| (b, full_rc)),
            if is_dark { 2.25 } else { 2.75 },
            true,
            dpi,
        );
        let day_names = ["SUNDAY", "MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY"];
        let mon_names = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
        let dow_str = day_names[(local_time.wDayOfWeek as usize).min(6)];
        let mon_str = mon_names[((local_time.wMonth as usize).saturating_sub(1)).min(11)];
        let day_num = format!("{}", local_time.wDay);
        canvas.draw_text(dow_str, &small_c_fmt, D2D_RECT_F { left: cal.left + s(10.0, dpi), top: cal.top + s(14.0, dpi), right: cal.right - s(10.0, dpi), bottom: cal.top + s(30.0, dpi) }, &red_b);
        if let Ok(day_fmt) = canvas.text_format(w!("Segoe UI Variable Display"), s(46.0, dpi), DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER) {
            canvas.draw_text(&day_num, &day_fmt, D2D_RECT_F { left: cal.left, top: cal.top + s(28.0, dpi), right: cal.right, bottom: cal.bottom - s(30.0, dpi) }, &text_b);
        }
        canvas.draw_text(mon_str, &center_fmt, D2D_RECT_F { left: cal.left + s(10.0, dpi), top: cal.bottom - s(32.0, dpi), right: cal.right - s(10.0, dpi), bottom: cal.bottom - s(12.0, dpi) }, &muted_b);

        // 4B. Right 1x1 Live Ticking macOS Analog Clock Widget (matching `01:48`)
        let clk = lay.clock_card;
        canvas.draw_tahoe_liquid_glass(
            clk,
            s(22.0, dpi),
            &st.config,
            bmp_opt.as_ref().map(|b| (b, full_rc)),
            if is_dark { 2.25 } else { 2.75 },
            true,
            dpi,
        );
        let ccx = (clk.left + clk.right) * 0.5;
        let ccy = (clk.top + clk.bottom) * 0.5;
        let dial_r = ((clk.right - clk.left).min(clk.bottom - clk.top) * 0.42).max(s(36.0, dpi));
        unsafe {
            if let Ok(dial_bg) = canvas.solid_brush(if is_dark { 0.12 } else { 1.0 }, if is_dark { 0.14 } else { 1.0 }, if is_dark { 0.18 } else { 1.0 }, 0.94) {
                canvas.rt.FillEllipse(
                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: ccx, y: ccy }, radiusX: dial_r, radiusY: dial_r },
                    &dial_bg,
                );
            }
            // 12 crisp hour ticks
            for i in 0..12 {
                let ang = (i as f32) * (std::f32::consts::TAU / 12.0) - std::f32::consts::FRAC_PI_2;
                let r_in = dial_r * if i % 3 == 0 { 0.78 } else { 0.85 };
                let r_out = dial_r * 0.92;
                canvas.rt.DrawLine(
                    D2D_POINT_2F { x: ccx + ang.cos() * r_in, y: ccy + ang.sin() * r_in },
                    D2D_POINT_2F { x: ccx + ang.cos() * r_out, y: ccy + ang.sin() * r_out },
                    &text_b,
                    if i % 3 == 0 { 1.8 * dpi } else { 1.1 * dpi },
                    None,
                );
            }
            // Hour, Minute, and Orange Second hands
            let hr_f = (local_time.wHour % 12) as f32 + local_time.wMinute as f32 / 60.0;
            let min_f = local_time.wMinute as f32 + local_time.wSecond as f32 / 60.0;
            let sec_f = local_time.wSecond as f32;
            let hr_ang = (hr_f / 12.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let min_ang = (min_f / 60.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let sec_ang = (sec_f / 60.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;

            canvas.rt.DrawLine(
                D2D_POINT_2F { x: ccx, y: ccy },
                D2D_POINT_2F { x: ccx + hr_ang.cos() * dial_r * 0.50, y: ccy + hr_ang.sin() * dial_r * 0.50 },
                &text_b,
                2.8 * dpi,
                None,
            );
            canvas.rt.DrawLine(
                D2D_POINT_2F { x: ccx, y: ccy },
                D2D_POINT_2F { x: ccx + min_ang.cos() * dial_r * 0.72, y: ccy + min_ang.sin() * dial_r * 0.72 },
                &text_b,
                2.0 * dpi,
                None,
            );
            canvas.rt.DrawLine(
                D2D_POINT_2F { x: ccx - sec_ang.cos() * dial_r * 0.16, y: ccy - sec_ang.sin() * dial_r * 0.16 },
                D2D_POINT_2F { x: ccx + sec_ang.cos() * dial_r * 0.80, y: ccy + sec_ang.sin() * dial_r * 0.80 },
                &orange_b,
                1.2 * dpi,
                None,
            );
            canvas.rt.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: ccx, y: ccy }, radiusX: 2.6 * dpi, radiusY: 2.6 * dpi },
                &orange_b,
            );
        }

        // 5. Bottom "Edit Widgets…" Frosted Pill
        let ep = lay.edit_pill;
        if ep.bottom <= hf - s(4.0, dpi) {
            let er = (ep.bottom - ep.top) * 0.5;
            canvas.draw_tahoe_liquid_glass(
                ep,
                er,
                &st.config,
                bmp_opt.as_ref().map(|b| (b, full_rc)),
                if st.hover_zone == 1 { 2.85 } else { 2.25 },
                true,
                dpi,
            );
            canvas.draw_text("Edit Widgets…", &center_fmt, ep, &text_b);
        }
    }

    canvas.end_draw_layered(hwnd, st.screen_x + slide_x, st.screen_y, alpha_u8);
}

fn hit(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

unsafe extern "system" fn nc_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut NotificationState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_NC_ANIM {
                let p = (st.anim_start.elapsed().as_secs_f32() / 0.20).clamp(0.0, 1.0);
                render_nc(hwnd, st, p);
                if p >= 1.0 {
                    let _ = KillTimer(hwnd, TIMER_NC_ANIM);
                }
            } else if wparam.0 == TIMER_NC_CLOCK {
                render_nc(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE && st.anim_start.elapsed().as_millis() > 260 {
                let _ = KillTimer(hwnd, TIMER_NC_ANIM);
                let _ = KillTimer(hwnd, TIMER_NC_CLOCK);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 as u16 == VK_ESCAPE.0 {
                let _ = KillTimer(hwnd, TIMER_NC_ANIM);
                let _ = KillTimer(hwnd, TIMER_NC_CLOCK);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let lay = compute_nc_layout(st);
            let hz = if lay.clear_pill.as_ref().is_some_and(|r| hit(r, x, y)) {
                0
            } else if hit(&lay.edit_pill, x, y) {
                1
            } else {
                -1
            };
            if hz != st.hover_zone {
                st.hover_zone = hz;
                render_nc(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let lay = compute_nc_layout(st);
            if lay.clear_pill.as_ref().is_some_and(|r| hit(r, x, y)) {
                st.notifications_cleared = true;
                render_nc(hwnd, st, 1.0);
            } else if hit(&lay.edit_pill, x, y) {
                let _ = ShowWindow(hwnd, SW_HIDE);
                dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0);
            } else if !(lay.notif_card.as_ref().is_some_and(|r| hit(r, x, y))
                || hit(&lay.weather_card, x, y)
                || hit(&lay.batteries_card, x, y)
                || hit(&lay.cal_card, x, y)
                || hit(&lay.clock_card, x, y))
            {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
