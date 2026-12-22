use std::sync::OnceLock;
use std::time::Instant;

use glassforge_common::graphics::{capture_blurred_desktop_bgra, GlassCanvas};
use glassforge_common::{
    GlassConfig, HOST_ACTION_CYCLE_ICON_STYLE, HOST_ACTION_CYCLE_PRESET,
    HOST_ACTION_OPEN_SPOTLIGHT, HOST_ACTION_OPEN_STUDIO, HOST_ACTION_RESTORE_SHELL,
    HOST_ACTION_SET_BLUR, HOST_ACTION_SET_OPACITY, HOST_ACTION_TOGGLE_DOCK,
    HOST_ACTION_TOGGLE_FOCUS, HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT, HOST_ACTION_TOGGLE_THEME,
    HOST_ACTION_TOGGLE_WINDOWS, ICON_STYLE_CLEAR, ICON_STYLE_DARK, ICON_STYLE_TINTED,
};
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
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture, VK_ESCAPE};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, IsWindowVisible, KillTimer,
    LoadCursorW, RegisterClassW, SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE,
    SW_HIDE, SW_SHOW, WA_INACTIVE, WM_ACTIVATE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MOUSEMOVE, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::dispatch_host_action;
use crate::system_info::SystemSnapshot;

const CC_CLASS: PCWSTR = w!("GlassForgeControlCenterWnd");
const TIMER_CC_ANIM: usize = 301;
static CLASS_REG: OnceLock<()> = OnceLock::new();

#[derive(Clone, Copy, PartialEq, Eq)]
enum DragSlider {
    None,
    Blur,
    Opacity,
}

struct ControlCenterState {
    config: GlassConfig,
    snapshot: SystemSnapshot,
    dpi_scale: f32,
    canvas: Option<GlassCanvas>,
    backdrop: Option<(u32, u32, Vec<u8>)>,
    screen_x: i32,
    screen_y: i32,
    win_w: i32,
    win_h: i32,
    hover_zone: i32,
    dragging: DragSlider,
    anim_start: Instant,
}

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

pub struct ControlCenterWindow {
    pub hwnd: HWND,
    state_ptr: *mut ControlCenterState,
}

impl ControlCenterWindow {
    pub fn new(config: GlassConfig, snapshot: SystemSnapshot, dpi_scale: f32) -> Option<Self> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            CLASS_REG.get_or_init(|| {
                let wc = WNDCLASSW {
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(cc_wnd_proc),
                    hInstance: hinst,
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: CC_CLASS,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
            });

            let w = s(344.0, dpi_scale) as i32;
            let h = s(436.0, dpi_scale) as i32;

            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                CC_CLASS,
                w!("GlassForge Control Center"),
                WS_POPUP,
                0,
                0,
                w,
                h,
                None,
                None,
                hinst,
                None,
            )
            .ok()?;

            let boxed = Box::new(ControlCenterState {
                config,
                snapshot,
                dpi_scale,
                canvas: GlassCanvas::new().ok(),
                backdrop: None,
                screen_x: 0,
                screen_y: 0,
                win_w: w,
                win_h: h,
                hover_zone: -1,
                dragging: DragSlider::None,
                anim_start: Instant::now(),
            });
            let state_ptr = Box::into_raw(boxed);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

            Some(Self { hwnd, state_ptr })
        }
    }

    pub fn toggle(&self, right_edge_x: i32, top_y: i32) {
        unsafe {
            if IsWindowVisible(self.hwnd).as_bool() {
                self.hide();
            } else {
                let st = &mut *self.state_ptr;
                let dpi = st.dpi_scale;
                let w = s(344.0, dpi) as i32;
                let h = s(436.0, dpi) as i32;
                let x = (right_edge_x - w - s(10.0, dpi) as i32).max(4);
                let y = top_y + s(4.0, dpi) as i32;
                st.screen_x = x;
                st.screen_y = y;
                st.win_w = w;
                st.win_h = h;
                st.hover_zone = -1;
                st.dragging = DragSlider::None;

                // Capture live blurred desktop strictly behind our modular floating capsules!
                st.backdrop = capture_blurred_desktop_bgra(
                    x,
                    y,
                    w,
                    h,
                    st.config.blur_sigma.max(26),
                    1.20,
                );
                st.anim_start = Instant::now();

                let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE);
                paint_control_center(self.hwnd, st, 0.08);
                let _ = ShowWindow(self.hwnd, SW_SHOW);
                let _ = SetForegroundWindow(self.hwnd);
                let _ = SetTimer(self.hwnd, TIMER_CC_ANIM, 16, None);
            }
        }
    }

    pub fn update(&self, config: GlassConfig, snapshot: SystemSnapshot) {
        unsafe {
            if !self.state_ptr.is_null() {
                let st = &mut *self.state_ptr;
                st.config = config;
                st.snapshot = snapshot;
                if IsWindowVisible(self.hwnd).as_bool() {
                    paint_control_center(self.hwnd, st, 1.0);
                }
            }
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_CC_ANIM);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for ControlCenterWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_invalid() {
                let _ = KillTimer(self.hwnd, TIMER_CC_ANIM);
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

/// Authentic macOS Tahoe 26 Modular Floating Control Center geometry (NO outer container box!).
struct CcZones {
    wifi_pill: D2D_RECT_F,
    btn_bt: D2D_RECT_F,
    btn_glass: D2D_RECT_F,
    preset_card: D2D_RECT_F,
    preset_prev: D2D_RECT_F,
    preset_next: D2D_RECT_F,
    focus_pill: D2D_RECT_F,
    btn_dock: D2D_RECT_F,
    btn_menubar_style: D2D_RECT_F,
    blur_card: D2D_RECT_F,
    blur_track: D2D_RECT_F,
    opacity_card: D2D_RECT_F,
    opacity_track: D2D_RECT_F,
    orb_theme: D2D_RECT_F,
    orb_icons: D2D_RECT_F,
    orb_spotlight: D2D_RECT_F,
    orb_restore: D2D_RECT_F,
    edit_pill: D2D_RECT_F,
}

fn compute_zones(wf: f32, dpi: f32) -> CcZones {
    let pad = s(14.0, dpi);
    let gap = s(10.0, dpi);
    let inner_w = wf - pad * 2.0;
    let col_w = (inner_w - gap) * 0.5;
    let pill_h = s(54.0, dpi);
    let orb_d = s(54.0, dpi);

    // Row 1-2 Left: Wi-Fi pill + 2 circles (Bluetooth, Liquid Glass)
    let y1 = pad;
    let wifi_pill = D2D_RECT_F {
        left: pad,
        top: y1,
        right: pad + col_w,
        bottom: y1 + pill_h,
    };

    let y2 = wifi_pill.bottom + gap;
    let pair_gap = (col_w - orb_d * 2.0).max(s(8.0, dpi));
    let btn_bt = D2D_RECT_F {
        left: pad,
        top: y2,
        right: pad + orb_d,
        bottom: y2 + orb_d,
    };
    let btn_glass = D2D_RECT_F {
        left: pad + orb_d + pair_gap,
        top: y2,
        right: pad + orb_d * 2.0 + pair_gap,
        bottom: y2 + orb_d,
    };

    // Row 1-2 Right: Now Playing / Tahoe Preset tall glass card
    let r_left = pad + col_w + gap;
    let preset_card = D2D_RECT_F {
        left: r_left,
        top: y1,
        right: pad + inner_w,
        bottom: y2 + orb_d,
    };
    let ctrl_top = preset_card.bottom - s(36.0, dpi);
    let preset_prev = D2D_RECT_F {
        left: preset_card.left + s(12.0, dpi),
        top: ctrl_top,
        right: preset_card.left + col_w * 0.5 - s(4.0, dpi),
        bottom: preset_card.bottom - s(10.0, dpi),
    };
    let preset_next = D2D_RECT_F {
        left: preset_card.left + col_w * 0.5 + s(4.0, dpi),
        top: ctrl_top,
        right: preset_card.right - s(12.0, dpi),
        bottom: preset_card.bottom - s(10.0, dpi),
    };

    // Row 3: Focus pill (left) + Tahoe Dock orb + Menu Bar style orb (right)
    let y3 = preset_card.bottom + gap;
    let focus_pill = D2D_RECT_F {
        left: pad,
        top: y3,
        right: pad + col_w,
        bottom: y3 + pill_h,
    };
    let btn_dock = D2D_RECT_F {
        left: r_left,
        top: y3,
        right: r_left + orb_d,
        bottom: y3 + orb_d,
    };
    let btn_menubar_style = D2D_RECT_F {
        left: pad + inner_w - orb_d,
        top: y3,
        right: pad + inner_w,
        bottom: y3 + orb_d,
    };

    // Row 4: Display / Backdrop Blur Slider Card
    let y4 = y3 + pill_h + gap;
    let slider_card_h = s(58.0, dpi);
    let blur_card = D2D_RECT_F {
        left: pad,
        top: y4,
        right: pad + inner_w,
        bottom: y4 + slider_card_h,
    };
    let blur_track = D2D_RECT_F {
        left: blur_card.left + s(16.0, dpi),
        top: blur_card.top + s(32.0, dpi),
        right: blur_card.right - s(16.0, dpi),
        bottom: blur_card.top + s(46.0, dpi),
    };

    // Row 5: Sound / Glass Opacity Slider Card
    let y5 = blur_card.bottom + gap;
    let opacity_card = D2D_RECT_F {
        left: pad,
        top: y5,
        right: pad + inner_w,
        bottom: y5 + slider_card_h,
    };
    let opacity_track = D2D_RECT_F {
        left: opacity_card.left + s(16.0, dpi),
        top: opacity_card.top + s(32.0, dpi),
        right: opacity_card.right - s(16.0, dpi),
        bottom: opacity_card.top + s(46.0, dpi),
    };

    // Row 6: 4 Circular Liquid Glass Action Orbs
    let y6 = opacity_card.bottom + gap;
    let orb4_d = s(52.0, dpi);
    let orb4_gap = (inner_w - orb4_d * 4.0) / 3.0;
    let orb_theme = D2D_RECT_F {
        left: pad,
        top: y6,
        right: pad + orb4_d,
        bottom: y6 + orb4_d,
    };
    let orb_icons = D2D_RECT_F {
        left: pad + (orb4_d + orb4_gap),
        top: y6,
        right: pad + (orb4_d + orb4_gap) + orb4_d,
        bottom: y6 + orb4_d,
    };
    let orb_spotlight = D2D_RECT_F {
        left: pad + (orb4_d + orb4_gap) * 2.0,
        top: y6,
        right: pad + (orb4_d + orb4_gap) * 2.0 + orb4_d,
        bottom: y6 + orb4_d,
    };
    let orb_restore = D2D_RECT_F {
        left: pad + inner_w - orb4_d,
        top: y6,
        right: pad + inner_w,
        bottom: y6 + orb4_d,
    };

    // Row 7: Centered "Edit Controls" frosted glass pill (`frame_25_389.3s.png`)
    let y7 = y6 + orb4_d + s(12.0, dpi);
    let edit_w = s(122.0, dpi);
    let edit_h = s(28.0, dpi);
    let edit_pill = D2D_RECT_F {
        left: (wf - edit_w) * 0.5,
        top: y7,
        right: (wf + edit_w) * 0.5,
        bottom: y7 + edit_h,
    };

    CcZones {
        wifi_pill,
        btn_bt,
        btn_glass,
        preset_card,
        preset_prev,
        preset_next,
        focus_pill,
        btn_dock,
        btn_menubar_style,
        blur_card,
        blur_track,
        opacity_card,
        opacity_track,
        orb_theme,
        orb_icons,
        orb_spotlight,
        orb_restore,
        edit_pill,
    }
}

fn hit_rect(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn open_shell(target: &str) {
    let mut wide: Vec<u16> = target.encode_utf16().collect();
    wide.push(0);
    unsafe {
        let _ = ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), None, None, SW_SHOW);
    }
}

fn paint_control_center(hwnd: HWND, st: &mut ControlCenterState, anim_p: f32) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi_scale;

    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let slide_y = ((1.0 - ease) * -s(10.0, dpi)).round() as i32;
    let alpha_u8 = (ease * 255.0).round().clamp(16.0, 255.0) as u8;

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
    let z = compute_zones(wf, dpi);
    let is_dark = st.config.effective_is_dark();
    let (ar, ag, ab) = st.config.accent_rgb_f(false);
    let (ah_r, ah_g, ah_b) = st.config.accent_rgb_f(true);

    // Helper: draw one independent floating Tahoe 26 Liquid Glass capsule/orb
    let draw_module = |rc: D2D_RECT_F, rad: f32, hovered: bool, active_tint: bool| {
        let boost = if hovered { 1.32 } else { 1.10 };
        canvas.draw_tahoe_liquid_glass(
            rc,
            rad,
            &st.config,
            bmp_opt.as_ref().map(|b| (b, full_rc)),
            boost,
            true,
            dpi,
        );
        if active_tint {
            if let Ok(tint_b) = canvas.solid_brush(ar, ag, ab, if is_dark { 0.38 } else { 0.30 }) {
                unsafe {
                    canvas.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: rc,
                            radiusX: rad,
                            radiusY: rad,
                        },
                        &tint_b,
                    );
                }
            }
        }
    };

    // High-contrast crisp luminous white typography (just like macOS Tahoe 26 Control Center `frame_25`)
    if let (
        Ok(white_b),
        Ok(white_sub),
        Ok(accent_b),
        Ok(accent_hi),
        Ok(dark_ink),
        Ok(track_b),
        Ok(title_fmt),
        Ok(sub_fmt),
        Ok(center_fmt),
        Ok(glyph_fmt),
        Ok(right_fmt),
    ) = (
        canvas.solid_brush(1.0, 1.0, 1.0, 0.97),
        canvas.solid_brush(0.95, 0.98, 1.0, 0.80),
        canvas.solid_brush(ar, ag, ab, 0.96),
        canvas.solid_brush(ah_r, ah_g, ah_b, 0.98),
        canvas.solid_brush(0.08, 0.12, 0.18, 0.92),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.28),
        canvas.text_format(
            w!("Segoe UI Variable Display"),
            s(12.5, dpi),
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(10.5, dpi),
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
        canvas.text_format(
            w!("Segoe UI Variable Display"),
            s(18.0, dpi),
            DWRITE_FONT_WEIGHT_BOLD,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Consolas"),
            s(11.0, dpi),
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_TEXT_ALIGNMENT_TRAILING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
    ) {
        // 1. Wi-Fi Floating Capsule Pill (`frame_25_389.3s.png`)
        let pill_r = (z.wifi_pill.bottom - z.wifi_pill.top) * 0.5;
        draw_module(z.wifi_pill, pill_r, st.hover_zone == 0, st.snapshot.wifi_connected);
        let wcx = z.wifi_pill.left + s(27.0, dpi);
        let wcy = (z.wifi_pill.top + z.wifi_pill.bottom) * 0.5;
        unsafe {
            canvas.rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: wcx, y: wcy },
                    radiusX: s(17.5, dpi),
                    radiusY: s(17.5, dpi),
                },
                if st.snapshot.wifi_connected { &white_b } else { &track_b },
            );
            // Wi-Fi arc glyph inside badge
            let gcol = if st.snapshot.wifi_connected { &accent_b } else { &white_b };
            let wy = wcy + s(4.8, dpi);
            canvas.rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: wcx, y: wy },
                    radiusX: s(1.7, dpi),
                    radiusY: s(1.7, dpi),
                },
                gcol,
            );
            for (i, span) in [(1, 4.4f32), (2, 7.4f32)] {
                let ya = wy - s(i as f32 * 3.2, dpi);
                let half = s(span, dpi);
                canvas.rt.DrawLine(
                    D2D_POINT_2F { x: wcx - half, y: ya + s(1.1, dpi) },
                    D2D_POINT_2F { x: wcx, y: ya - s(1.2, dpi) },
                    gcol,
                    1.7 * dpi,
                    None,
                );
                canvas.rt.DrawLine(
                    D2D_POINT_2F { x: wcx, y: ya - s(1.2, dpi) },
                    D2D_POINT_2F { x: wcx + half, y: ya + s(1.1, dpi) },
                    gcol,
                    1.7 * dpi,
                    None,
                );
            }
        }
        canvas.draw_text_shadowed(
            "Wi-Fi",
            &title_fmt,
            D2D_RECT_F {
                left: z.wifi_pill.left + s(52.0, dpi),
                top: z.wifi_pill.top + s(8.0, dpi),
                right: z.wifi_pill.right - s(10.0, dpi),
                bottom: z.wifi_pill.top + s(27.0, dpi),
            },
            &white_b,
            0.28,
            dpi,
        );
        canvas.draw_text_shadowed(
            if st.snapshot.wifi_connected { "Connected" } else { "Off" },
            &sub_fmt,
            D2D_RECT_F {
                left: z.wifi_pill.left + s(52.0, dpi),
                top: z.wifi_pill.top + s(27.0, dpi),
                right: z.wifi_pill.right - s(10.0, dpi),
                bottom: z.wifi_pill.bottom - s(7.0, dpi),
            },
            &white_sub,
            0.24,
            dpi,
        );

        // 2. Two Active Circular Liquid Glass Orbs under Wi-Fi: Bluetooth + Liquid Glass
        let draw_orb_toggle = |rc: D2D_RECT_F, active: bool, hovered: bool, sym: &str| {
            let rad = (rc.right - rc.left) * 0.5;
            if active {
                // Luminous frosted pearl-glass active orb (matches macOS Tahoe 26 `frame_25` white glass spheres)
                canvas.draw_tahoe_liquid_glass(
                    rc,
                    rad,
                    &st.config,
                    bmp_opt.as_ref().map(|b| (b, full_rc)),
                    if hovered { 2.8 } else { 2.5 },
                    true,
                    dpi,
                );
                let pearl_stops = [
                    D2D1_GRADIENT_STOP {
                        position: 0.0,
                        color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 0.92 },
                    },
                    D2D1_GRADIENT_STOP {
                        position: 1.0,
                        color: D2D1_COLOR_F { r: 0.88, g: 0.94, b: 1.0, a: 0.80 },
                    },
                ];
                if let Ok(pg) = canvas.vertical_gradient(rc.top, rc.bottom, &pearl_stops) {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT { rect: rc, radiusX: rad, radiusY: rad },
                            &pg,
                        );
                    }
                }
                if let Ok(rim) = canvas.solid_brush(1.0, 1.0, 1.0, 0.92) {
                    unsafe {
                        canvas.rt.DrawRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: D2D_RECT_F {
                                    left: rc.left + 0.8,
                                    top: rc.top + 0.8,
                                    right: rc.right - 0.8,
                                    bottom: rc.bottom - 0.8,
                                },
                                radiusX: (rad - 0.8).max(1.0),
                                radiusY: (rad - 0.8).max(1.0),
                            },
                            &rim,
                            1.25,
                            None,
                        );
                    }
                }
                canvas.draw_text(sym, &glyph_fmt, rc, &accent_b);
            } else {
                draw_module(rc, rad, hovered, false);
                canvas.draw_text_shadowed(sym, &glyph_fmt, rc, &white_b, 0.25, dpi);
            }
        };

        draw_orb_toggle(z.btn_bt, true, st.hover_zone == 1, "ᛒ");
        draw_orb_toggle(
            z.btn_glass,
            st.config.enable_windows != 0,
            st.hover_zone == 2,
            "◈",
        );

        // 3. Top-Right Tall Square Card: Tahoe Glass Preset / Now Playing Card (`frame_25`)
        draw_module(z.preset_card, s(24.0, dpi), st.hover_zone == 3, false);
        // Luminous accent-tinted glass art tile inside top-left of card
        let art_rc = D2D_RECT_F {
            left: z.preset_card.left + s(14.0, dpi),
            top: z.preset_card.top + s(13.0, dpi),
            right: z.preset_card.left + s(52.0, dpi),
            bottom: z.preset_card.top + s(51.0, dpi),
        };
        let art_stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: D2D1_COLOR_F { r: ah_r, g: ah_g, b: ah_b, a: 0.78 },
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: D2D1_COLOR_F { r: ar, g: ag, b: ab, a: 0.56 },
            },
        ];
        if let Ok(art_bg) = canvas.vertical_gradient(art_rc.top, art_rc.bottom, &art_stops) {
            unsafe {
                canvas.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: art_rc,
                        radiusX: s(11.0, dpi),
                        radiusY: s(11.0, dpi),
                    },
                    &art_bg,
                );
            }
        }
        canvas.draw_text("✦", &glyph_fmt, art_rc, &white_b);
        canvas.draw_text_shadowed(
            "Tahoe 26",
            &right_fmt,
            D2D_RECT_F {
                left: art_rc.right + s(4.0, dpi),
                top: z.preset_card.top + s(14.0, dpi),
                right: z.preset_card.right - s(13.0, dpi),
                bottom: z.preset_card.top + s(30.0, dpi),
            },
            &white_sub,
            0.26,
            dpi,
        );
        canvas.draw_text_shadowed(
            st.config.palette().label,
            &title_fmt,
            D2D_RECT_F {
                left: z.preset_card.left + s(14.0, dpi),
                top: z.preset_card.top + s(56.0, dpi),
                right: z.preset_card.right - s(10.0, dpi),
                bottom: z.preset_card.top + s(73.0, dpi),
            },
            &white_b,
            0.30,
            dpi,
        );
        canvas.draw_text_shadowed(
            "Liquid Refraction",
            &sub_fmt,
            D2D_RECT_F {
                left: z.preset_card.left + s(14.0, dpi),
                top: z.preset_card.top + s(72.0, dpi),
                right: z.preset_card.right - s(10.0, dpi),
                bottom: z.preset_card.top + s(86.0, dpi),
            },
            &white_sub,
            0.24,
            dpi,
        );
        // Transport-style prev/next preset switcher
        for (rc, lbl, hz) in [(z.preset_prev, "◀", 14), (z.preset_next, "▶", 15)] {
            if st.hover_zone == hz {
                unsafe {
                    canvas.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: rc,
                            radiusX: s(8.0, dpi),
                            radiusY: s(8.0, dpi),
                        },
                        &track_b,
                    );
                }
            }
            canvas.draw_text_shadowed(lbl, &center_fmt, rc, &white_b, 0.25, dpi);
        }

        // 4. Row 3: Focus Pill + Dock Orb + Menu Bar Style Orb
        let fr = (z.focus_pill.bottom - z.focus_pill.top) * 0.5;
        draw_module(z.focus_pill, fr, st.hover_zone == 4, st.config.focus_mode != 0);
        let fcx = z.focus_pill.left + s(27.0, dpi);
        let fcy = (z.focus_pill.top + z.focus_pill.bottom) * 0.5;
        unsafe {
            canvas.rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: fcx, y: fcy },
                    radiusX: s(17.5, dpi),
                    radiusY: s(17.5, dpi),
                },
                if st.config.focus_mode != 0 { &white_b } else { &track_b },
            );
        }
        canvas.draw_text(
            "☾",
            &glyph_fmt,
            D2D_RECT_F {
                left: fcx - s(16.0, dpi),
                top: fcy - s(16.0, dpi),
                right: fcx + s(16.0, dpi),
                bottom: fcy + s(16.0, dpi),
            },
            if st.config.focus_mode != 0 { &accent_b } else { &white_b },
        );
        canvas.draw_text_shadowed(
            "Focus",
            &title_fmt,
            D2D_RECT_F {
                left: z.focus_pill.left + s(52.0, dpi),
                top: z.focus_pill.top + s(8.0, dpi),
                right: z.focus_pill.right - s(10.0, dpi),
                bottom: z.focus_pill.top + s(27.0, dpi),
            },
            &white_b,
            0.28,
            dpi,
        );
        canvas.draw_text_shadowed(
            if st.config.focus_mode != 0 { "Active" } else { "Off" },
            &sub_fmt,
            D2D_RECT_F {
                left: z.focus_pill.left + s(52.0, dpi),
                top: z.focus_pill.top + s(27.0, dpi),
                right: z.focus_pill.right - s(10.0, dpi),
                bottom: z.focus_pill.bottom - s(7.0, dpi),
            },
            &white_sub,
            0.24,
            dpi,
        );

        let dr = (z.btn_dock.right - z.btn_dock.left) * 0.5;
        draw_module(z.btn_dock, dr, st.hover_zone == 5, st.config.enable_dock != 0);
        canvas.draw_text_shadowed("◫", &glyph_fmt, z.btn_dock, &white_b, 0.28, dpi);

        let mr = (z.btn_menubar_style.right - z.btn_menubar_style.left) * 0.5;
        draw_module(
            z.btn_menubar_style,
            mr,
            st.hover_zone == 6,
            st.config.menubar_transparent != 0,
        );
        canvas.draw_text_shadowed("◰", &glyph_fmt, z.btn_menubar_style, &white_b, 0.28, dpi);

        // 5. Row 4 & 5: Authentic macOS Tahoe 26 Liquid Glass Slider Capsules (`Display` / `Sound` style)
        let draw_tahoe_slider = |card: D2D_RECT_F,
                                 track: D2D_RECT_F,
                                 label: &str,
                                 val_str: &str,
                                 frac: f32,
                                 hovered: bool| {
            draw_module(card, s(22.0, dpi), hovered, false);
            canvas.draw_text_shadowed(
                label,
                &title_fmt,
                D2D_RECT_F {
                    left: card.left + s(16.0, dpi),
                    top: card.top + s(8.0, dpi),
                    right: card.right - s(72.0, dpi),
                    bottom: card.top + s(26.0, dpi),
                },
                &white_b,
                0.28,
                dpi,
            );
            canvas.draw_text_shadowed(
                val_str,
                &right_fmt,
                D2D_RECT_F {
                    left: card.right - s(76.0, dpi),
                    top: card.top + s(8.0, dpi),
                    right: card.right - s(16.0, dpi),
                    bottom: card.top + s(26.0, dpi),
                },
                &white_sub,
                0.24,
                dpi,
            );

            // Thin translucent track + glowing filled bar + iconic white pill thumb knob!
            let cy = (track.top + track.bottom) * 0.5;
            let bar_h = s(5.0, dpi);
            let bar_rc = D2D_RECT_F {
                left: track.left,
                top: cy - bar_h * 0.5,
                right: track.right,
                bottom: cy + bar_h * 0.5,
            };
            unsafe {
                canvas.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: bar_rc,
                        radiusX: bar_h * 0.5,
                        radiusY: bar_h * 0.5,
                    },
                    &track_b,
                );
            }
            let knob_w = s(24.0, dpi);
            let knob_h = s(14.0, dpi);
            let span = (track.right - track.left - knob_w).max(1.0);
            let knob_l = track.left + span * frac.clamp(0.0, 1.0);
            let fill_r = knob_l + knob_w * 0.5;
            unsafe {
                canvas.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: bar_rc.left,
                            top: bar_rc.top,
                            right: fill_r.max(bar_rc.left + bar_h),
                            bottom: bar_rc.bottom,
                        },
                        radiusX: bar_h * 0.5,
                        radiusY: bar_h * 0.5,
                    },
                    &white_b,
                );
                // Glowing white Tahoe capsule thumb knob
                let knob_rc = D2D_RECT_F {
                    left: knob_l,
                    top: cy - knob_h * 0.5,
                    right: knob_l + knob_w,
                    bottom: cy + knob_h * 0.5,
                };
                canvas.draw_soft_shadow(knob_rc, knob_h * 0.5, dpi, 0.7);
                canvas.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: knob_rc,
                        radiusX: knob_h * 0.5,
                        radiusY: knob_h * 0.5,
                    },
                    &white_b,
                );
            }
        };

        let blur_frac = ((st.config.blur_sigma.saturating_sub(4)) as f32 / 44.0).clamp(0.0, 1.0);
        let blur_lbl = format!("{} px", st.config.blur_sigma);
        draw_tahoe_slider(
            z.blur_card,
            z.blur_track,
            "Backdrop Blur",
            &blur_lbl,
            blur_frac,
            st.hover_zone == 7 || st.dragging == DragSlider::Blur,
        );

        let op_frac =
            ((st.config.opacity_percent.saturating_sub(20)) as f32 / 65.0).clamp(0.0, 1.0);
        let op_lbl = format!("{} %", st.config.opacity_percent);
        draw_tahoe_slider(
            z.opacity_card,
            z.opacity_track,
            "Glass Opacity",
            &op_lbl,
            op_frac,
            st.hover_zone == 8 || st.dragging == DragSlider::Opacity,
        );

        // 6. Row 6: 4 Circular Liquid Glass Action Orbs (`frame_25`)
        let icon_sym = match st.config.icon_style {
            ICON_STYLE_DARK => "◐",
            ICON_STYLE_CLEAR => "◇",
            ICON_STYLE_TINTED => "◉",
            _ => "❖",
        };
        let orbs = [
            (z.orb_theme, if is_dark { "☀" } else { "◑" }, 9, is_dark),
            (z.orb_icons, icon_sym, 10, st.config.icon_style != 0),
            (z.orb_spotlight, "⌕", 11, false),
            (z.orb_restore, "↺", 12, false),
        ];
        for (orc, sym, zid, tinted) in orbs {
            let r = (orc.right - orc.left) * 0.5;
            draw_module(orc, r, st.hover_zone == zid, tinted);
            canvas.draw_text_shadowed(sym, &glyph_fmt, orc, &white_b, 0.28, dpi);
        }

        // 7. Row 7: Centered "Edit Controls" frosted capsule pill (`frame_25`)
        let er = (z.edit_pill.bottom - z.edit_pill.top) * 0.5;
        draw_module(z.edit_pill, er, st.hover_zone == 13, false);
        canvas.draw_text_shadowed("Edit Controls", &center_fmt, z.edit_pill, &white_b, 0.26, dpi);

        let _ = (&accent_hi, &dark_ink);
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y + slide_y, alpha_u8);
}

fn update_slider_from_x(st: &mut ControlCenterState, slider: DragSlider, x: f32) {
    let z = compute_zones(st.win_w as f32, st.dpi_scale);
    match slider {
        DragSlider::Blur => {
            let frac = ((x - z.blur_track.left) / (z.blur_track.right - z.blur_track.left).max(1.0))
                .clamp(0.0, 1.0);
            let blur = (4.0 + frac * 44.0).round() as u32;
            if blur != st.config.blur_sigma {
                st.config.blur_sigma = blur;
                dispatch_host_action(HOST_ACTION_SET_BLUR, blur.clamp(4, 48));
            }
        }
        DragSlider::Opacity => {
            let frac = ((x - z.opacity_track.left)
                / (z.opacity_track.right - z.opacity_track.left).max(1.0))
            .clamp(0.0, 1.0);
            let op = (20.0 + frac * 65.0).round() as u32;
            if op != st.config.opacity_percent {
                st.config.opacity_percent = op;
                dispatch_host_action(HOST_ACTION_SET_OPACITY, op.clamp(20, 85));
            }
        }
        DragSlider::None => {}
    }
}

unsafe extern "system" fn cc_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ControlCenterState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_CC_ANIM {
                let p = (st.anim_start.elapsed().as_secs_f32() / 0.17).clamp(0.0, 1.0);
                paint_control_center(hwnd, st, p);
                if p >= 1.0 {
                    let _ = KillTimer(hwnd, TIMER_CC_ANIM);
                }
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            let low = (wparam.0 & 0xFFFF) as u32;
            if low == WA_INACTIVE {
                st.dragging = DragSlider::None;
                let _ = ReleaseCapture();
                let _ = KillTimer(hwnd, TIMER_CC_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 as u16 == VK_ESCAPE.0 {
                let _ = KillTimer(hwnd, TIMER_CC_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            if st.dragging != DragSlider::None {
                let sdr = st.dragging;
                update_slider_from_x(st, sdr, x);
                paint_control_center(hwnd, st, 1.0);
                return LRESULT(0);
            }
            let z = compute_zones(st.win_w as f32, st.dpi_scale);
            let hz = if hit_rect(&z.wifi_pill, x, y) {
                0
            } else if hit_rect(&z.btn_bt, x, y) {
                1
            } else if hit_rect(&z.btn_glass, x, y) {
                2
            } else if hit_rect(&z.preset_prev, x, y) {
                14
            } else if hit_rect(&z.preset_next, x, y) {
                15
            } else if hit_rect(&z.preset_card, x, y) {
                3
            } else if hit_rect(&z.focus_pill, x, y) {
                4
            } else if hit_rect(&z.btn_dock, x, y) {
                5
            } else if hit_rect(&z.btn_menubar_style, x, y) {
                6
            } else if hit_rect(&z.blur_card, x, y) {
                7
            } else if hit_rect(&z.opacity_card, x, y) {
                8
            } else if hit_rect(&z.orb_theme, x, y) {
                9
            } else if hit_rect(&z.orb_icons, x, y) {
                10
            } else if hit_rect(&z.orb_spotlight, x, y) {
                11
            } else if hit_rect(&z.orb_restore, x, y) {
                12
            } else if hit_rect(&z.edit_pill, x, y) {
                13
            } else {
                -1
            };
            if hz != st.hover_zone {
                st.hover_zone = hz;
                paint_control_center(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let z = compute_zones(st.win_w as f32, st.dpi_scale);

            if hit_rect(&z.wifi_pill, x, y) {
                let _ = ShowWindow(hwnd, SW_HIDE);
                open_shell("ms-settings:network-wifi");
            } else if hit_rect(&z.btn_bt, x, y) {
                let _ = ShowWindow(hwnd, SW_HIDE);
                open_shell("ms-settings:bluetooth");
            } else if hit_rect(&z.btn_glass, x, y) {
                dispatch_host_action(HOST_ACTION_TOGGLE_WINDOWS, 0);
            } else if hit_rect(&z.preset_prev, x, y) {
                dispatch_host_action(HOST_ACTION_CYCLE_PRESET, 0);
            } else if hit_rect(&z.preset_next, x, y) || hit_rect(&z.preset_card, x, y) {
                dispatch_host_action(HOST_ACTION_CYCLE_PRESET, 1);
            } else if hit_rect(&z.focus_pill, x, y) {
                dispatch_host_action(HOST_ACTION_TOGGLE_FOCUS, 0);
            } else if hit_rect(&z.btn_dock, x, y) {
                dispatch_host_action(HOST_ACTION_TOGGLE_DOCK, 0);
            } else if hit_rect(&z.btn_menubar_style, x, y) {
                dispatch_host_action(HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT, 0);
            } else if hit_rect(&z.blur_card, x, y) {
                st.dragging = DragSlider::Blur;
                let _ = SetCapture(hwnd);
                update_slider_from_x(st, DragSlider::Blur, x);
                paint_control_center(hwnd, st, 1.0);
            } else if hit_rect(&z.opacity_card, x, y) {
                st.dragging = DragSlider::Opacity;
                let _ = SetCapture(hwnd);
                update_slider_from_x(st, DragSlider::Opacity, x);
                paint_control_center(hwnd, st, 1.0);
            } else if hit_rect(&z.orb_theme, x, y) {
                dispatch_host_action(HOST_ACTION_TOGGLE_THEME, 0);
            } else if hit_rect(&z.orb_icons, x, y) {
                dispatch_host_action(HOST_ACTION_CYCLE_ICON_STYLE, 0);
            } else if hit_rect(&z.orb_spotlight, x, y) {
                let _ = ShowWindow(hwnd, SW_HIDE);
                dispatch_host_action(HOST_ACTION_OPEN_SPOTLIGHT, 0);
            } else if hit_rect(&z.orb_restore, x, y) {
                let _ = ShowWindow(hwnd, SW_HIDE);
                dispatch_host_action(HOST_ACTION_RESTORE_SHELL, 0);
            } else if hit_rect(&z.edit_pill, x, y) {
                let _ = ShowWindow(hwnd, SW_HIDE);
                dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0);
            } else {
                // Clicked transparent gap outside capsules -> dismiss cleanly
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if st.dragging != DragSlider::None {
                st.dragging = DragSlider::None;
                let _ = ReleaseCapture();
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
