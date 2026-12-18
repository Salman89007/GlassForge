use std::sync::OnceLock;

use glassforge_common::dwm::apply_overlay_acrylic;
use glassforge_common::graphics::GlassCanvas;
use glassforge_common::{
    GlassConfig, HOST_ACTION_OPEN_STUDIO, HOST_ACTION_RESTORE_SHELL, HOST_ACTION_SET_BLUR,
    HOST_ACTION_SET_PRESET, HOST_ACTION_TOGGLE_DOCK, HOST_ACTION_TOGGLE_FOCUS,
    HOST_ACTION_TOGGLE_MENUBAR, HOST_ACTION_TOGGLE_WINDOWS, PRESET_CLEAR, PRESET_MIDNIGHT,
    PRESET_TINTED,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, InvalidateRect, PAINTSTRUCT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, GetWindowLongPtrW,
    IsWindowVisible, LoadCursorW, RegisterClassW, SetForegroundWindow, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW,
    SWP_NOACTIVATE, SW_HIDE, SW_SHOW, WA_INACTIVE, WM_ACTIVATE, WM_LBUTTONDOWN, WM_MOUSEMOVE,
    WM_PAINT, WNDCLASSW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::dispatch_host_action;
use crate::system_info::SystemSnapshot;

const CC_CLASS: PCWSTR = w!("GlassForgeControlCenterWnd");
static CLASS_REG: OnceLock<()> = OnceLock::new();

struct ControlCenterState {
    config: GlassConfig,
    snapshot: SystemSnapshot,
    dpi_scale: f32,
    canvas: Option<GlassCanvas>,
    hover_zone: i32,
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

            let w = s(332.0, dpi_scale) as i32;
            let h = s(336.0, dpi_scale) as i32;

            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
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
                hover_zone: -1,
            });
            let state_ptr = Box::into_raw(boxed);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

            apply_overlay_acrylic(hwnd, &config, 0.85, true);

            Some(Self { hwnd, state_ptr })
        }
    }

    pub fn toggle(&self, right_edge_x: i32, top_y: i32) {
        unsafe {
            if IsWindowVisible(self.hwnd).as_bool() {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            } else {
                let st = &*self.state_ptr;
                let w = s(332.0, st.dpi_scale) as i32;
                let h = s(336.0, st.dpi_scale) as i32;
                let x = (right_edge_x - w - s(10.0, st.dpi_scale) as i32).max(8);
                let y = top_y + s(8.0, st.dpi_scale) as i32;
                let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE);
                apply_overlay_acrylic(self.hwnd, &st.config, 0.85, true);
                let _ = ShowWindow(self.hwnd, SW_SHOW);
                let _ = SetForegroundWindow(self.hwnd);
                let _ = InvalidateRect(self.hwnd, None, false);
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
                    apply_overlay_acrylic(self.hwnd, &st.config, 0.85, true);
                    let _ = InvalidateRect(self.hwnd, None, false);
                }
            }
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for ControlCenterWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_invalid() {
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

struct CcZones {
    tile_glass: D2D_RECT_F,
    tile_dock: D2D_RECT_F,
    tile_menubar: D2D_RECT_F,
    tile_focus: D2D_RECT_F,
    blur_bar: D2D_RECT_F,
    preset_clear: D2D_RECT_F,
    preset_tinted: D2D_RECT_F,
    preset_midnight: D2D_RECT_F,
    btn_studio: D2D_RECT_F,
    btn_restore: D2D_RECT_F,
}

fn compute_zones(w: f32, dpi: f32) -> CcZones {
    let pad = s(14.0, dpi);
    let gap = s(8.0, dpi);
    let inner_w = w - pad * 2.0;

    let tile_y1 = s(42.0, dpi);
    let tile_h = s(48.0, dpi);
    let tile_w = (inner_w - gap) / 2.0;
    let tile_y2 = tile_y1 + tile_h + gap;

    let blur_card_y = tile_y2 + tile_h + s(10.0, dpi);
    let bar_y = blur_card_y + s(30.0, dpi);
    let bar_h = s(11.0, dpi);

    let preset_y = blur_card_y + s(58.0, dpi);
    let preset_h = s(32.0, dpi);
    let preset_w = (inner_w - gap * 2.0) / 3.0;

    let btn_y = preset_y + preset_h + s(12.0, dpi);
    let btn_h = s(36.0, dpi);

    CcZones {
        tile_glass: D2D_RECT_F {
            left: pad,
            top: tile_y1,
            right: pad + tile_w,
            bottom: tile_y1 + tile_h,
        },
        tile_dock: D2D_RECT_F {
            left: pad + tile_w + gap,
            top: tile_y1,
            right: pad + inner_w,
            bottom: tile_y1 + tile_h,
        },
        tile_menubar: D2D_RECT_F {
            left: pad,
            top: tile_y2,
            right: pad + tile_w,
            bottom: tile_y2 + tile_h,
        },
        tile_focus: D2D_RECT_F {
            left: pad + tile_w + gap,
            top: tile_y2,
            right: pad + inner_w,
            bottom: tile_y2 + tile_h,
        },
        blur_bar: D2D_RECT_F {
            left: pad + s(10.0, dpi),
            top: bar_y,
            right: pad + inner_w - s(10.0, dpi),
            bottom: bar_y + bar_h,
        },
        preset_clear: D2D_RECT_F {
            left: pad,
            top: preset_y,
            right: pad + preset_w,
            bottom: preset_y + preset_h,
        },
        preset_tinted: D2D_RECT_F {
            left: pad + preset_w + gap,
            top: preset_y,
            right: pad + preset_w * 2.0 + gap,
            bottom: preset_y + preset_h,
        },
        preset_midnight: D2D_RECT_F {
            left: pad + (preset_w + gap) * 2.0,
            top: preset_y,
            right: pad + inner_w,
            bottom: preset_y + preset_h,
        },
        btn_studio: D2D_RECT_F {
            left: pad,
            top: btn_y,
            right: pad + tile_w,
            bottom: btn_y + btn_h,
        },
        btn_restore: D2D_RECT_F {
            left: pad + tile_w + gap,
            top: btn_y,
            right: pad + inner_w,
            bottom: btn_y + btn_h,
        },
    }
}

fn hit_rect(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn paint_control_center(hwnd: HWND, st: &mut ControlCenterState) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);

    if let Some(canvas) = st.canvas.as_mut() {
        if canvas.begin_draw(w, h) {
            let wf = w as f32;
            let hf = h as f32;
            let dpi = st.dpi_scale;
            let is_dark = st.config.effective_is_dark();
            let radius = s((st.config.corner_radius as f32).clamp(10.0, 20.0), dpi);

            canvas.draw_liquid_glass_panel(
                D2D_RECT_F {
                    left: 0.0,
                    top: 0.0,
                    right: wf,
                    bottom: hf,
                },
                radius,
                &st.config,
                1.30,
            );

            // Exact GlassForge Design System palette tokens:
            // Dark on-surface #E1E3E4 / on-surface-variant #BECABC
            // Light on-surface #191C1D / on-surface-variant #3F493F
            let (text_r, text_g, text_b) = if is_dark {
                (0.882, 0.890, 0.894)
            } else {
                (0.098, 0.110, 0.114)
            };
            let (muted_r, muted_g, muted_b) = if is_dark {
                (0.745, 0.792, 0.737)
            } else {
                (0.247, 0.286, 0.247)
            };
            let (acc_r, acc_g, acc_b) = st.config.accent_rgb_f(false);
            let (acc_hi_r, acc_hi_g, acc_hi_b) = st.config.accent_rgb_f(is_dark);

            if let (
                Ok(text_brush),
                Ok(muted_brush),
                Ok(accent_solid),
                Ok(accent_text),
                Ok(white_brush),
                Ok(white_muted),
                Ok(card_bg),
                Ok(card_hover),
                Ok(border_brush),
                Ok(title_fmt),
                Ok(label_fmt),
                Ok(sub_fmt),
                Ok(center_fmt),
                Ok(right_fmt),
            ) = (
                canvas.solid_brush(text_r, text_g, text_b, 0.96),
                canvas.solid_brush(muted_r, muted_g, muted_b, 0.88),
                canvas.solid_brush(acc_r, acc_g, acc_b, 0.94),
                canvas.solid_brush(acc_hi_r, acc_hi_g, acc_hi_b, 1.0),
                canvas.solid_brush(1.0, 1.0, 1.0, 0.98),
                canvas.solid_brush(1.0, 1.0, 1.0, 0.82),
                canvas.solid_brush(
                    1.0,
                    1.0,
                    1.0,
                    if is_dark { 0.11 } else { 0.62 },
                ),
                canvas.solid_brush(
                    1.0,
                    1.0,
                    1.0,
                    if is_dark { 0.20 } else { 0.82 },
                ),
                canvas.solid_brush(
                    1.0,
                    1.0,
                    1.0,
                    if is_dark { 0.16 } else { 0.65 },
                ),
                canvas.text_format(
                    w!("Segoe UI Variable Display"),
                    s(13.0, dpi),
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                ),
                canvas.text_format(
                    w!("Segoe UI Variable Text"),
                    s(12.0, dpi),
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
                    w!("Consolas"),
                    s(11.0, dpi),
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_TEXT_ALIGNMENT_TRAILING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                ),
            ) {
                let pad = s(14.0, dpi);
                canvas.draw_text(
                    "GlassForge Quick Controls",
                    &title_fmt,
                    D2D_RECT_F {
                        left: pad,
                        top: s(10.0, dpi),
                        right: wf - s(82.0, dpi),
                        bottom: s(32.0, dpi),
                    },
                    &text_brush,
                );

                // DWM OK badge
                let badge_rc = D2D_RECT_F {
                    left: wf - pad - s(64.0, dpi),
                    top: s(12.0, dpi),
                    right: wf - pad,
                    bottom: s(30.0, dpi),
                };
                if let Ok(badge_bg) = canvas.solid_brush(acc_hi_r, acc_hi_g, acc_hi_b, 0.20) {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: badge_rc,
                                radiusX: s(9.0, dpi),
                                radiusY: s(9.0, dpi),
                            },
                            &badge_bg,
                        );
                    }
                }
                canvas.draw_text("DWM OK", &center_fmt, badge_rc, &accent_text);

                let zones = compute_zones(wf, dpi);

                let draw_tile = |r: D2D_RECT_F, active: bool, hovered: bool| {
                    let rr = D2D1_ROUNDED_RECT {
                        rect: r,
                        radiusX: s(10.0, dpi),
                        radiusY: s(10.0, dpi),
                    };
                    unsafe {
                        if active {
                            canvas.rt.FillRoundedRectangle(&rr, &accent_solid);
                        } else if hovered {
                            canvas.rt.FillRoundedRectangle(&rr, &card_hover);
                        } else {
                            canvas.rt.FillRoundedRectangle(&rr, &card_bg);
                        }
                        canvas.rt.DrawRoundedRectangle(&rr, &border_brush, 1.0, None);
                    }
                };

                // 2x2 Quick Toggle Tiles matching System Tray & Quick Toggles design
                let tiles = [
                    (
                        zones.tile_glass,
                        "Liquid Glass",
                        if st.config.enable_windows != 0 {
                            "Active"
                        } else {
                            "Off"
                        },
                        st.config.enable_windows != 0,
                        0,
                    ),
                    (
                        zones.tile_dock,
                        "Tahoe Dock",
                        if st.config.enable_dock != 0 {
                            "Classic"
                        } else {
                            "Off"
                        },
                        st.config.enable_dock != 0,
                        1,
                    ),
                    (
                        zones.tile_menubar,
                        "Menu Bar",
                        if st.config.enable_menubar != 0 {
                            "Bridged"
                        } else {
                            "Off"
                        },
                        st.config.enable_menubar != 0,
                        2,
                    ),
                    (
                        zones.tile_focus,
                        "Focus Mode",
                        if st.config.focus_mode != 0 {
                            "On"
                        } else {
                            "Off"
                        },
                        st.config.focus_mode != 0,
                        3,
                    ),
                ];

                for (rect, title, sub, active, zid) in tiles {
                    draw_tile(rect, active, st.hover_zone == zid);
                    let fg = if active { &white_brush } else { &text_brush };
                    let sg = if active { &white_muted } else { &muted_brush };
                    canvas.draw_text(
                        title,
                        &label_fmt,
                        D2D_RECT_F {
                            left: rect.left + s(10.0, dpi),
                            top: rect.top + s(6.0, dpi),
                            right: rect.right - s(8.0, dpi),
                            bottom: rect.top + s(25.0, dpi),
                        },
                        fg,
                    );
                    canvas.draw_text(
                        sub,
                        &sub_fmt,
                        D2D_RECT_F {
                            left: rect.left + s(10.0, dpi),
                            top: rect.top + s(24.0, dpi),
                            right: rect.right - s(8.0, dpi),
                            bottom: rect.bottom - s(4.0, dpi),
                        },
                        sg,
                    );
                }

                // Backdrop Blur Slider Card
                let blur_card = D2D_RECT_F {
                    left: pad,
                    top: zones.blur_bar.top - s(30.0, dpi),
                    right: wf - pad,
                    bottom: zones.blur_bar.bottom + s(12.0, dpi),
                };
                draw_tile(blur_card, false, false);

                canvas.draw_text(
                    "Backdrop Blur",
                    &label_fmt,
                    D2D_RECT_F {
                        left: blur_card.left + s(10.0, dpi),
                        top: blur_card.top + s(5.0, dpi),
                        right: blur_card.right - s(64.0, dpi),
                        bottom: blur_card.top + s(24.0, dpi),
                    },
                    &text_brush,
                );
                let blur_str = format!("{} px", st.config.blur_sigma);
                canvas.draw_text(
                    &blur_str,
                    &right_fmt,
                    D2D_RECT_F {
                        left: blur_card.right - s(68.0, dpi),
                        top: blur_card.top + s(5.0, dpi),
                        right: blur_card.right - s(10.0, dpi),
                        bottom: blur_card.top + s(24.0, dpi),
                    },
                    &accent_text,
                );

                let bar = zones.blur_bar;
                let bar_r = (bar.bottom - bar.top) * 0.5;
                if let Ok(track_brush) = canvas.solid_brush(0.45, 0.50, 0.46, 0.30) {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: bar,
                                radiusX: bar_r,
                                radiusY: bar_r,
                            },
                            &track_brush,
                        );
                    }
                }
                let frac =
                    ((st.config.blur_sigma.saturating_sub(4)) as f32 / 44.0).clamp(0.05, 1.0);
                unsafe {
                    canvas.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: bar.left,
                                top: bar.top,
                                right: bar.left + (bar.right - bar.left) * frac,
                                bottom: bar.bottom,
                            },
                            radiusX: bar_r,
                            radiusY: bar_r,
                        },
                        &accent_solid,
                    );
                }

                // Preset Strip
                let presets = [
                    (zones.preset_clear, "Clear", PRESET_CLEAR, 5),
                    (zones.preset_tinted, "Tinted", PRESET_TINTED, 6),
                    (zones.preset_midnight, "Midnight", PRESET_MIDNIGHT, 7),
                ];
                for (r, name, id, zid) in presets {
                    let is_act = st.config.preset == id;
                    draw_tile(r, is_act, st.hover_zone == zid);
                    canvas.draw_text(
                        name,
                        &center_fmt,
                        r,
                        if is_act { &white_brush } else { &text_brush },
                    );
                }

                // Footer action buttons
                draw_tile(zones.btn_studio, true, st.hover_zone == 8);
                canvas.draw_text("Open Workbench", &center_fmt, zones.btn_studio, &white_brush);

                draw_tile(zones.btn_restore, false, st.hover_zone == 9);
                canvas.draw_text(
                    "Restore Win11",
                    &center_fmt,
                    zones.btn_restore,
                    &text_brush,
                );
            }

            canvas.end_draw_to_hdc(hdc);
        }
    }

    unsafe {
        let _ = EndPaint(hwnd, &ps);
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
        WM_PAINT => {
            paint_control_center(hwnd, st);
            LRESULT(0)
        }
        WM_ACTIVATE => {
            let low = (wparam.0 & 0xFFFF) as u32;
            if low == WA_INACTIVE {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let z = compute_zones((rc.right - rc.left) as f32, st.dpi_scale);
            let hz = if hit_rect(&z.tile_glass, x, y) {
                0
            } else if hit_rect(&z.tile_dock, x, y) {
                1
            } else if hit_rect(&z.tile_menubar, x, y) {
                2
            } else if hit_rect(&z.tile_focus, x, y) {
                3
            } else if hit_rect(&z.blur_bar, x, y) {
                4
            } else if hit_rect(&z.preset_clear, x, y) {
                5
            } else if hit_rect(&z.preset_tinted, x, y) {
                6
            } else if hit_rect(&z.preset_midnight, x, y) {
                7
            } else if hit_rect(&z.btn_studio, x, y) {
                8
            } else if hit_rect(&z.btn_restore, x, y) {
                9
            } else {
                -1
            };
            if hz != st.hover_zone {
                st.hover_zone = hz;
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let z = compute_zones((rc.right - rc.left) as f32, st.dpi_scale);

            if hit_rect(&z.tile_glass, x, y) {
                dispatch_host_action(HOST_ACTION_TOGGLE_WINDOWS, 0);
            } else if hit_rect(&z.tile_dock, x, y) {
                dispatch_host_action(HOST_ACTION_TOGGLE_DOCK, 0);
            } else if hit_rect(&z.tile_menubar, x, y) {
                let _ = ShowWindow(hwnd, SW_HIDE);
                dispatch_host_action(HOST_ACTION_TOGGLE_MENUBAR, 0);
            } else if hit_rect(&z.tile_focus, x, y) {
                dispatch_host_action(HOST_ACTION_TOGGLE_FOCUS, 0);
            } else if hit_rect(&z.blur_bar, x, y) {
                let frac = ((x - z.blur_bar.left)
                    / (z.blur_bar.right - z.blur_bar.left).max(1.0))
                    .clamp(0.0, 1.0);
                let blur = (4.0 + frac * 44.0).round() as u32;
                dispatch_host_action(HOST_ACTION_SET_BLUR, blur.clamp(4, 48));
            } else if hit_rect(&z.preset_clear, x, y) {
                dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_CLEAR);
            } else if hit_rect(&z.preset_tinted, x, y) {
                dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_TINTED);
            } else if hit_rect(&z.preset_midnight, x, y) {
                dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_MIDNIGHT);
            } else if hit_rect(&z.btn_studio, x, y) {
                let _ = ShowWindow(hwnd, SW_HIDE);
                dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0);
            } else if hit_rect(&z.btn_restore, x, y) {
                let _ = ShowWindow(hwnd, SW_HIDE);
                dispatch_host_action(HOST_ACTION_RESTORE_SHELL, 0);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
