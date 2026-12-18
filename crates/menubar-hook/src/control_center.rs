use std::sync::OnceLock;

use glassforge_common::dwm::apply_overlay_acrylic;
use glassforge_common::graphics::GlassCanvas;
use glassforge_common::{
    GlassConfig, HOST_ACTION_OPEN_STUDIO, HOST_ACTION_RESTORE_SHELL, HOST_ACTION_SET_BLUR,
    HOST_ACTION_SET_PRESET, PRESET_CLEAR, PRESET_MIDNIGHT, PRESET_TINTED,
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
use windows::Win32::UI::Shell::ShellExecuteW;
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

            let w = s(316.0, dpi_scale) as i32;
            let h = s(274.0, dpi_scale) as i32;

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
                let w = s(316.0, st.dpi_scale) as i32;
                let h = s(274.0, st.dpi_scale) as i32;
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
    wifi: D2D_RECT_F,
    bluetooth: D2D_RECT_F,
    preset_clear: D2D_RECT_F,
    preset_tinted: D2D_RECT_F,
    preset_midnight: D2D_RECT_F,
    refraction_bar: D2D_RECT_F,
    btn_studio: D2D_RECT_F,
    btn_restore: D2D_RECT_F,
}

fn compute_zones(w: f32, dpi: f32) -> CcZones {
    let pad = s(14.0, dpi);
    let gap = s(8.0, dpi);
    let inner_w = w - pad * 2.0;

    let tile_y = s(44.0, dpi);
    let tile_h = s(44.0, dpi);
    let tile_w = (inner_w - gap) / 2.0;

    let preset_y = tile_y + tile_h + s(10.0, dpi);
    let preset_h = s(34.0, dpi);
    let preset_w = (inner_w - gap * 2.0) / 3.0;

    let refr_card_y = preset_y + preset_h + s(10.0, dpi);
    let bar_y = refr_card_y + s(32.0, dpi);
    let bar_h = s(12.0, dpi);

    let btn_y = refr_card_y + s(64.0, dpi);
    let btn_h = s(36.0, dpi);

    CcZones {
        wifi: D2D_RECT_F {
            left: pad,
            top: tile_y,
            right: pad + tile_w,
            bottom: tile_y + tile_h,
        },
        bluetooth: D2D_RECT_F {
            left: pad + tile_w + gap,
            top: tile_y,
            right: pad + inner_w,
            bottom: tile_y + tile_h,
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
        refraction_bar: D2D_RECT_F {
            left: pad + s(10.0, dpi),
            top: bar_y,
            right: pad + inner_w - s(10.0, dpi),
            bottom: bar_y + bar_h,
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

fn open_uri(uri: &str) {
    let mut wide: Vec<u16> = uri.encode_utf16().collect();
    wide.push(0);
    unsafe {
        let _ = ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(wide.as_ptr()),
            None,
            None,
            SW_SHOW,
        );
    }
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
            let pal = st.config.palette();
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
                1.25,
            );

            let (text_r, text_g, text_b) = if pal.is_dark {
                (0.92, 0.94, 0.95)
            } else {
                (0.10, 0.11, 0.12)
            };
            let (muted_r, muted_g, muted_b) = if pal.is_dark {
                (0.72, 0.78, 0.74)
            } else {
                (0.25, 0.29, 0.25)
            };
            let (accent_r, accent_g, accent_b) = if pal.is_dark {
                (0.47, 0.86, 0.55)
            } else {
                (0.0, 0.40, 0.17)
            };

            let Ok(text_brush) = canvas.solid_brush(text_r, text_g, text_b, 0.96) else {
                canvas.end_draw_to_hdc(hdc);
                unsafe {
                    let _ = EndPaint(hwnd, &ps);
                }
                return;
            };
            let Ok(muted_brush) = canvas.solid_brush(muted_r, muted_g, muted_b, 0.88) else {
                canvas.end_draw_to_hdc(hdc);
                unsafe {
                    let _ = EndPaint(hwnd, &ps);
                }
                return;
            };
            let Ok(accent_brush) = canvas.solid_brush(accent_r, accent_g, accent_b, 1.0) else {
                canvas.end_draw_to_hdc(hdc);
                unsafe {
                    let _ = EndPaint(hwnd, &ps);
                }
                return;
            };
            let Ok(white_brush) = canvas.solid_brush(1.0, 1.0, 1.0, 0.98) else {
                canvas.end_draw_to_hdc(hdc);
                unsafe {
                    let _ = EndPaint(hwnd, &ps);
                }
                return;
            };

            let card_bg = if pal.is_dark {
                canvas.solid_brush(1.0, 1.0, 1.0, 0.11)
            } else {
                canvas.solid_brush(1.0, 1.0, 1.0, 0.56)
            };
            let card_hover = if pal.is_dark {
                canvas.solid_brush(1.0, 1.0, 1.0, 0.19)
            } else {
                canvas.solid_brush(1.0, 1.0, 1.0, 0.78)
            };
            let border_brush = if pal.is_dark {
                canvas.solid_brush(1.0, 1.0, 1.0, 0.16)
            } else {
                canvas.solid_brush(1.0, 1.0, 1.0, 0.65)
            };

            if let (
                Ok(title_fmt),
                Ok(label_fmt),
                Ok(center_fmt),
                Ok(right_fmt),
                Ok(card_bg),
                Ok(card_hover),
                Ok(border_brush),
            ) = (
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
                card_bg,
                card_hover,
                border_brush,
            ) {
                let pad = s(14.0, dpi);
                // Header
                canvas.draw_text(
                    "Control Center",
                    &title_fmt,
                    D2D_RECT_F {
                        left: pad,
                        top: s(10.0, dpi),
                        right: wf - s(86.0, dpi),
                        bottom: s(34.0, dpi),
                    },
                    &text_brush,
                );

                // DWM OK badge
                let badge_rc = D2D_RECT_F {
                    left: wf - pad - s(64.0, dpi),
                    top: s(13.0, dpi),
                    right: wf - pad,
                    bottom: s(31.0, dpi),
                };
                if let Ok(badge_bg) = canvas.solid_brush(accent_r, accent_g, accent_b, 0.18) {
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
                canvas.draw_text("DWM OK", &center_fmt, badge_rc, &accent_brush);

                let zones = compute_zones(wf, dpi);

                // Helper to paint tile
                let draw_tile = |r: D2D_RECT_F, active: bool, hovered: bool| {
                    let rr = D2D1_ROUNDED_RECT {
                        rect: r,
                        radiusX: s(10.0, dpi),
                        radiusY: s(10.0, dpi),
                    };
                    unsafe {
                        if active {
                            canvas.rt.FillRoundedRectangle(&rr, &accent_brush);
                        } else if hovered {
                            canvas.rt.FillRoundedRectangle(&rr, &card_hover);
                        } else {
                            canvas.rt.FillRoundedRectangle(&rr, &card_bg);
                        }
                        canvas.rt.DrawRoundedRectangle(&rr, &border_brush, 1.0, None);
                    }
                };

                // Wi-Fi & Bluetooth tiles
                draw_tile(zones.wifi, false, st.hover_zone == 0);
                let wifi_label = if st.snapshot.wifi_connected {
                    "Wi-Fi · Online"
                } else {
                    "Wi-Fi · Offline"
                };
                canvas.draw_text(
                    wifi_label,
                    &label_fmt,
                    D2D_RECT_F {
                        left: zones.wifi.left + s(10.0, dpi),
                        top: zones.wifi.top,
                        right: zones.wifi.right - s(8.0, dpi),
                        bottom: zones.wifi.bottom,
                    },
                    &text_brush,
                );

                draw_tile(zones.bluetooth, false, st.hover_zone == 1);
                canvas.draw_text(
                    "Bluetooth",
                    &label_fmt,
                    D2D_RECT_F {
                        left: zones.bluetooth.left + s(10.0, dpi),
                        top: zones.bluetooth.top,
                        right: zones.bluetooth.right - s(8.0, dpi),
                        bottom: zones.bluetooth.bottom,
                    },
                    &text_brush,
                );

                // Preset Strip
                let presets = [
                    (zones.preset_clear, "Clear", PRESET_CLEAR, 2),
                    (zones.preset_tinted, "Mist", PRESET_TINTED, 3),
                    (zones.preset_midnight, "Midnight", PRESET_MIDNIGHT, 4),
                ];
                for (r, name, id, z_idx) in presets {
                    let is_act = st.config.preset == id;
                    draw_tile(r, is_act, st.hover_zone == z_idx);
                    canvas.draw_text(
                        name,
                        &center_fmt,
                        r,
                        if is_act { &white_brush } else { &text_brush },
                    );
                }

                // Display Refraction Card
                let refr_card = D2D_RECT_F {
                    left: pad,
                    top: zones.refraction_bar.top - s(32.0, dpi),
                    right: wf - pad,
                    bottom: zones.refraction_bar.bottom + s(12.0, dpi),
                };
                draw_tile(refr_card, false, false);

                canvas.draw_text(
                    "Display Refraction",
                    &label_fmt,
                    D2D_RECT_F {
                        left: refr_card.left + s(10.0, dpi),
                        top: refr_card.top + s(6.0, dpi),
                        right: refr_card.right - s(60.0, dpi),
                        bottom: refr_card.top + s(26.0, dpi),
                    },
                    &text_brush,
                );
                let blur_str = format!("{} px", st.config.blur_sigma);
                canvas.draw_text(
                    &blur_str,
                    &right_fmt,
                    D2D_RECT_F {
                        left: refr_card.right - s(66.0, dpi),
                        top: refr_card.top + s(6.0, dpi),
                        right: refr_card.right - s(10.0, dpi),
                        bottom: refr_card.top + s(26.0, dpi),
                    },
                    &muted_brush,
                );

                // Progress bar track + fill
                let bar = zones.refraction_bar;
                let bar_r = (bar.bottom - bar.top) / 2.0;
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
                let frac = ((st.config.blur_sigma.saturating_sub(4)) as f32 / 44.0).clamp(0.05, 1.0);
                let fill_rect = D2D_RECT_F {
                    left: bar.left,
                    top: bar.top,
                    right: bar.left + (bar.right - bar.left) * frac,
                    bottom: bar.bottom,
                };
                unsafe {
                    canvas.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: fill_rect,
                            radiusX: bar_r,
                            radiusY: bar_r,
                        },
                        &accent_brush,
                    );
                }

                // Bottom quick buttons
                draw_tile(zones.btn_studio, true, st.hover_zone == 6);
                canvas.draw_text("Open Studio", &center_fmt, zones.btn_studio, &white_brush);

                draw_tile(zones.btn_restore, false, st.hover_zone == 7);
                canvas.draw_text("Restore Win11", &center_fmt, zones.btn_restore, &text_brush);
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
            let zones = compute_zones((rc.right - rc.left) as f32, st.dpi_scale);
            let z = if hit_rect(&zones.wifi, x, y) {
                0
            } else if hit_rect(&zones.bluetooth, x, y) {
                1
            } else if hit_rect(&zones.preset_clear, x, y) {
                2
            } else if hit_rect(&zones.preset_tinted, x, y) {
                3
            } else if hit_rect(&zones.preset_midnight, x, y) {
                4
            } else if hit_rect(&zones.refraction_bar, x, y) {
                5
            } else if hit_rect(&zones.btn_studio, x, y) {
                6
            } else if hit_rect(&zones.btn_restore, x, y) {
                7
            } else {
                -1
            };
            if z != st.hover_zone {
                st.hover_zone = z;
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let zones = compute_zones((rc.right - rc.left) as f32, st.dpi_scale);

            if hit_rect(&zones.wifi, x, y) {
                open_uri("ms-settings:network-wifi");
                let _ = ShowWindow(hwnd, SW_HIDE);
            } else if hit_rect(&zones.bluetooth, x, y) {
                open_uri("ms-settings:bluetooth");
                let _ = ShowWindow(hwnd, SW_HIDE);
            } else if hit_rect(&zones.preset_clear, x, y) {
                dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_CLEAR);
            } else if hit_rect(&zones.preset_tinted, x, y) {
                dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_TINTED);
            } else if hit_rect(&zones.preset_midnight, x, y) {
                dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_MIDNIGHT);
            } else if hit_rect(&zones.refraction_bar, x, y) {
                let frac = ((x - zones.refraction_bar.left)
                    / (zones.refraction_bar.right - zones.refraction_bar.left).max(1.0))
                    .clamp(0.0, 1.0);
                let blur = (4.0 + frac * 44.0).round() as u32;
                dispatch_host_action(HOST_ACTION_SET_BLUR, blur.clamp(4, 48));
            } else if hit_rect(&zones.btn_studio, x, y) {
                let _ = ShowWindow(hwnd, SW_HIDE);
                dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0);
            } else if hit_rect(&zones.btn_restore, x, y) {
                let _ = ShowWindow(hwnd, SW_HIDE);
                dispatch_host_action(HOST_ACTION_RESTORE_SHELL, 0);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
