use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::OnceLock;
use std::time::Instant;

use glassforge_common::dwm::apply_overlay_acrylic;
use glassforge_common::graphics::{
    convert_bgra_to_clear_glass, convert_bgra_to_dark_icon, convert_bgra_to_tinted_glass,
    GlassCanvas,
};
use glassforge_common::taskbar::{
    compute_tahoe_menubar_height, get_primary_monitor_info, get_window_class_name,
    has_popup_or_overlay_styles, is_excluded_window_class, is_normal_app_window,
    is_popup_menu_active,
};
use glassforge_common::{
    GlassConfig, DOCK_POS_BOTTOM, DOCK_POS_LEFT, DOCK_POS_RIGHT, HOST_ACTION_OPEN_STUDIO,
    HOST_ACTION_QUIT_APP, HOST_ACTION_RESTORE_SHELL, HOST_ACTION_SET_DOCK_POSITION,
    HOST_ACTION_SET_ICON_STYLE, HOST_ACTION_TOGGLE_DOCK_AUTOHIDE, ICON_STYLE_CLEAR,
    ICON_STYLE_DARK, ICON_STYLE_DEFAULT, ICON_STYLE_TINTED,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D1_GRADIENT_STOP,
    D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ELLIPSE, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
};
use windows::Win32::Graphics::Gdi::{ClientToScreen, CreateRoundRectRgn, SetWindowRgn};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    FindWindowW, GetCursorPos, GetForegroundWindow, GetWindow, GetWindowLongPtrW,
    GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, KillTimer, LoadCursorW,
    PostMessageW, PostQuitMessage, RegisterClassW, SetForegroundWindow, SetTimer,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, TrackPopupMenu, CS_HREDRAW, CS_VREDRAW,
    EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZESTART, GWL_EXSTYLE, GWL_STYLE, GWLP_USERDATA,
    GW_OWNER, HWND_TOPMOST, IDC_ARROW, MF_CHECKED, MF_SEPARATOR, MF_STRING, OBJID_WINDOW,
    SWP_NOACTIVATE, SW_HIDE, SW_SHOWNOACTIVATE, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD,
    WINEVENT_OUTOFCONTEXT, WM_APP, WM_DESTROY, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_NULL, WM_RBUTTONUP,
    WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::apps::{
    activate_or_launch_animated, build_dock_items, close_item_window, DockItem, DockItemKind,
    IconCache,
};
use crate::dispatch_host_action;
use crate::genie_anim::{
    animate_minimize_window, animate_restore_window, is_self_triggered, record_window_rect,
};

pub const WM_DOCK_UPDATE: u32 = WM_APP + 20;
pub const WM_DOCK_STOP: u32 = WM_APP + 21;
const WM_DOCK_INIT: u32 = WM_APP + 22;

static ACTIVE_DOCK_HWND: AtomicIsize = AtomicIsize::new(0);

const DOCK_CLASS: PCWSTR = w!("GlassForgeDockWnd");
const BACKDROP_CLASS: PCWSTR = w!("GlassForgeDockBackdropWnd");
const TIP_CLASS: PCWSTR = w!("GlassForgeDockTipWnd");
const TIMER_APPS: usize = 201;
const TIMER_ANIM: usize = 202;
const TIMER_AUTOHIDE: usize = 203;

static DOCK_CLASS_REG: OnceLock<()> = OnceLock::new();
static BACKDROP_CLASS_REG: OnceLock<()> = OnceLock::new();
static TIP_CLASS_REG: OnceLock<()> = OnceLock::new();

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

// ============================================================================
// AUTHENTIC macOS TAHOE 26 DOCK TOOLTIP (Frosted Capsule Pill + Pointer Tail!)
// Matches `frame_06_99.2s.png` ("FaceTime") & `frame_13_206.1s.png` ("System Settings")
// ============================================================================
struct TooltipState {
    text: String,
    config: GlassConfig,
    dpi_scale: f32,
    canvas: Option<GlassCanvas>,
}

struct DockTooltip {
    hwnd: HWND,
    state_ptr: *mut TooltipState,
}

impl DockTooltip {
    fn new(config: GlassConfig, dpi_scale: f32) -> Option<Self> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            TIP_CLASS_REG.get_or_init(|| {
                let wc = WNDCLASSW {
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(tip_wnd_proc),
                    hInstance: hinst,
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: TIP_CLASS,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
            });

            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
                TIP_CLASS,
                w!("Dock Tooltip"),
                WS_POPUP,
                0,
                0,
                120,
                42,
                None,
                None,
                hinst,
                None,
            )
            .ok()?;

            let state_ptr = Box::into_raw(Box::new(TooltipState {
                text: String::new(),
                config,
                dpi_scale,
                canvas: GlassCanvas::new().ok(),
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            Some(Self { hwnd, state_ptr })
        }
    }

    fn show_anchored(
        &self,
        label: &str,
        anchor_x: i32,
        anchor_y: i32,
        pill_screen_rc: RECT,
        config: GlassConfig,
    ) {
        unsafe {
            if self.state_ptr.is_null() {
                return;
            }
            let st = &mut *self.state_ptr;
            st.text = label.to_string();
            st.config = config;
            let dpi = st.dpi_scale;
            let pad = s(8.0, dpi);
            let tail = s(6.0, dpi);
            let body_w = ((label.len() as f32 * 7.2 + 26.0) * dpi).clamp(s(64.0, dpi), s(210.0, dpi));
            let body_h = s(26.0, dpi);

            let (win_w, win_h, x, y, body_rc, tip_pts) = match config.dock_position {
                DOCK_POS_LEFT => {
                    let ww = (body_w + pad * 2.0 + tail).round() as i32;
                    let wh = (body_h + pad * 2.0).round() as i32;
                    let sx = pill_screen_rc.right + s(6.0, dpi) as i32 - pad as i32;
                    let sy = anchor_y - wh / 2;
                    let brc = D2D_RECT_F {
                        left: pad + tail,
                        top: pad,
                        right: pad + tail + body_w,
                        bottom: pad + body_h,
                    };
                    let cy = (brc.top + brc.bottom) * 0.5;
                    let pts = [
                        D2D_POINT_2F { x: brc.left + 1.0, y: cy - tail * 0.85 },
                        D2D_POINT_2F { x: brc.left - tail, y: cy },
                        D2D_POINT_2F { x: brc.left + 1.0, y: cy + tail * 0.85 },
                    ];
                    (ww, wh, sx, sy, brc, pts)
                }
                DOCK_POS_RIGHT => {
                    let ww = (body_w + pad * 2.0 + tail).round() as i32;
                    let wh = (body_h + pad * 2.0).round() as i32;
                    let sx = pill_screen_rc.left - ww + pad as i32 - s(6.0, dpi) as i32;
                    let sy = anchor_y - wh / 2;
                    let brc = D2D_RECT_F {
                        left: pad,
                        top: pad,
                        right: pad + body_w,
                        bottom: pad + body_h,
                    };
                    let cy = (brc.top + brc.bottom) * 0.5;
                    let pts = [
                        D2D_POINT_2F { x: brc.right - 1.0, y: cy - tail * 0.85 },
                        D2D_POINT_2F { x: brc.right + tail, y: cy },
                        D2D_POINT_2F { x: brc.right - 1.0, y: cy + tail * 0.85 },
                    ];
                    (ww, wh, sx, sy, brc, pts)
                }
                _ => {
                    let ww = (body_w + pad * 2.0).round() as i32;
                    let wh = (body_h + pad * 2.0 + tail).round() as i32;
                    let sx = anchor_x - ww / 2;
                    // Lift cleanly above magnified Dock icons so pointer tail has crisp breathing room (`frame_06`/`frame_13`)
                    let mag_extra = if config.dock_magnification != 0 {
                        let scale_delta = (config.dock_wave_scale_pct.clamp(110, 175) as f32 / 100.0) - 1.0;
                        ((scale_delta * config.dock_icon_size as f32 * 0.92) - 8.0).max(0.0)
                    } else {
                        0.0
                    };
                    let sy = pill_screen_rc.top - wh + pad as i32 - s(10.0 + mag_extra, dpi) as i32;
                    let brc = D2D_RECT_F {
                        left: pad,
                        top: pad,
                        right: pad + body_w,
                        bottom: pad + body_h,
                    };
                    let cx = (brc.left + brc.right) * 0.5;
                    let pts = [
                        D2D_POINT_2F { x: cx - tail * 0.9, y: brc.bottom - 1.0 },
                        D2D_POINT_2F { x: cx, y: brc.bottom + tail },
                        D2D_POINT_2F { x: cx + tail * 0.9, y: brc.bottom - 1.0 },
                    ];
                    (ww, wh, sx, sy, brc, pts)
                }
            };

            if let Some(canvas) = st.canvas.as_mut() {
                if canvas.begin_draw(win_w, win_h) {
                    let is_dark = st.config.effective_is_dark();
                    let pill_r = body_h * 0.5;

                    canvas.draw_soft_shadow(body_rc, pill_r, dpi, 0.85);

                    // Frosted luminous Tahoe 26 tooltip capsule
                    let (br, bg, bb, ba) = if is_dark {
                        (0.14, 0.16, 0.20, 0.90)
                    } else {
                        (0.95, 0.97, 1.0, 0.92)
                    };
                    if let Ok(fill) = canvas.solid_brush(br, bg, bb, ba) {
                        let rr = D2D1_ROUNDED_RECT {
                            rect: body_rc,
                            radiusX: pill_r,
                            radiusY: pill_r,
                        };
                        canvas.rt.FillRoundedRectangle(&rr, &fill);

                        // Pointer tail matching `frame_06` ("FaceTime")
                        if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
                            if let Ok(sink) = path.Open() {
                                sink.BeginFigure(tip_pts[0], D2D1_FIGURE_BEGIN_FILLED);
                                sink.AddLine(tip_pts[1]);
                                sink.AddLine(tip_pts[2]);
                                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                                let _ = sink.Close();
                                canvas.rt.FillGeometry(&path, &fill, None);
                            }
                        }
                    }

                    // Crisp glass border
                    if let Ok(rim) = canvas.solid_brush(1.0, 1.0, 1.0, if is_dark { 0.26 } else { 0.82 }) {
                        let rr = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: body_rc.left + 0.6,
                                top: body_rc.top + 0.6,
                                right: body_rc.right - 0.6,
                                bottom: body_rc.bottom - 0.6,
                            },
                            radiusX: (pill_r - 0.6).max(1.0),
                            radiusY: (pill_r - 0.6).max(1.0),
                        };
                        canvas.rt.DrawRoundedRectangle(&rr, &rim, 1.1, None);
                    }

                    let (tr, tg, tb) = if is_dark {
                        (0.96, 0.97, 0.99)
                    } else {
                        (0.09, 0.11, 0.15)
                    };
                    if let (Ok(brush), Ok(fmt)) = (
                        canvas.solid_brush(tr, tg, tb, 0.96),
                        canvas.text_format(
                            w!("Segoe UI Variable Text"),
                            s(11.5, dpi),
                            DWRITE_FONT_WEIGHT_SEMI_BOLD,
                            DWRITE_TEXT_ALIGNMENT_CENTER,
                            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                        ),
                    ) {
                        canvas.draw_text(&st.text, &fmt, body_rc, &brush);
                    }

                    canvas.end_draw_layered(self.hwnd, x, y, 255);
                }
            }
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
    }

    fn hide(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for DockTooltip {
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

unsafe extern "system" fn tip_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn backdrop_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

// ============================================================================
// AUTHENTIC macOS TAHOE 26 LIQUID GLASS FLOATING DOCK
// Two-layer architecture:
//   1. `backdrop_hwnd`: Live 144Hz GPU Windows 11 Acrylic blur inside pill bounds
//   2. `hwnd`: 32bpp premultiplied alpha UpdateLayeredWindow with silky sub-pixel
//      anti-aliased Liquid Glass rim, soft drop shadow, dynamic pill widening,
//      unclipped wave magnification rising above the Dock, and spring launch bounce!
// ============================================================================
struct DockState {
    config: GlassConfig,
    dpi_scale: f32,
    backdrop_hwnd: HWND,
    items: Vec<DockItem>,
    icon_cache: IconCache,
    scales: Vec<f32>,
    bounces: Vec<Option<Instant>>,
    mouse_axis: Option<f32>,
    hovered_idx: Option<usize>,
    tracking_mouse: bool,
    animating: bool,
    autohide_target_visible: bool,
    autohide_progress: f32,
    startup_peek_ticks: u32,
    canvas: Option<GlassCanvas>,
    tooltip: Option<DockTooltip>,
    // Full foreground layered window screen bounds (includes headroom & expansion margins)
    win_x: i32,
    win_y: i32,
    win_w: i32,
    win_h: i32,
    // Current dynamic floating Liquid Glass pill rect in LOCAL window coordinates
    pill_local: D2D_RECT_F,
    // Current dynamic floating Liquid Glass pill rect in SCREEN coordinates
    pill_screen: RECT,
}

impl DockState {
    fn is_vertical(&self) -> bool {
        self.config.dock_position == DOCK_POS_LEFT || self.config.dock_position == DOCK_POS_RIGHT
    }

    fn base_icon_px(&self) -> f32 {
        s(self.config.dock_icon_size.clamp(32, 56) as f32, self.dpi_scale)
    }

    fn headroom_px(&self) -> f32 {
        s(46.0, self.dpi_scale)
    }

    fn shadow_pad_px(&self) -> f32 {
        s(14.0, self.dpi_scale)
    }

    fn divider_index(&self) -> usize {
        self.items
            .iter()
            .position(|it| it.kind == DockItemKind::GlassForgeStudio)
            .unwrap_or(self.items.len())
    }

    /// Computes dynamic icon slot centers, scaled sizes, and the exact smoothly-widening
    /// Liquid Glass pill bounds in local window coordinates!
    fn compute_dynamic_layout(&self) -> (D2D_RECT_F, Vec<f32>, Vec<f32>, f32) {
        let dpi = self.dpi_scale;
        let base_sz = self.base_icon_px();
        let n = self.items.len();
        let div_idx = self.divider_index();
        let pad_major = s(12.0, dpi);
        let gap = s(7.0, dpi);
        let div_gap = s(16.0, dpi);
        let pill_thickness = base_sz + s(20.0, dpi);

        let vertical = self.is_vertical();
        let major_total = if vertical {
            self.win_h as f32
        } else {
            self.win_w as f32
        };

        if n == 0 {
            let pill = self.make_pill_rect(major_total * 0.5 - 80.0, major_total * 0.5 + 80.0, pill_thickness);
            return (pill, Vec::new(), Vec::new(), major_total * 0.5);
        }

        let max_major = (major_total - self.shadow_pad_px() * 2.0).max(160.0);

        // Compute raw dynamic span from current spring-smoothed scales
        let mut raw_sizes = Vec::with_capacity(n);
        let mut span = pad_major * 2.0 + if div_idx < n { div_gap } else { 0.0 };
        for i in 0..n {
            let sc = self.scales.get(i).copied().unwrap_or(1.0);
            let sz = base_sz * sc;
            raw_sizes.push(sz);
            span += sz;
            if i + 1 < n {
                span += gap;
            }
        }

        let shrink = if span > max_major { max_major / span } else { 1.0 };
        let pill_len = (span * shrink).min(max_major);
        let start_major = (major_total - pill_len) * 0.5;
        let end_major = start_major + pill_len;

        let mut centers = Vec::with_capacity(n);
        let mut sizes = Vec::with_capacity(n);
        let mut pos = start_major + pad_major * shrink;
        let mut divider_pos = end_major - pad_major * shrink;

        for i in 0..n {
            if i == div_idx {
                divider_pos = pos + (div_gap * shrink - gap * shrink) * 0.5;
                pos += div_gap * shrink;
            }
            let sz = raw_sizes[i] * shrink;
            centers.push(pos + sz * 0.5);
            sizes.push(sz);
            pos += sz + gap * shrink;
        }

        let pill = self.make_pill_rect(start_major, end_major, pill_thickness);
        (pill, centers, sizes, divider_pos)
    }

    fn make_pill_rect(&self, major_start: f32, major_end: f32, thickness: f32) -> D2D_RECT_F {
        let head = self.headroom_px();
        let sp = self.shadow_pad_px();
        match self.config.dock_position {
            DOCK_POS_LEFT => D2D_RECT_F {
                left: sp,
                top: major_start,
                right: sp + thickness,
                bottom: major_end,
            },
            DOCK_POS_RIGHT => D2D_RECT_F {
                left: head,
                top: major_start,
                right: head + thickness,
                bottom: major_end,
            },
            _ => D2D_RECT_F {
                left: major_start,
                top: head,
                right: major_end,
                bottom: head + thickness,
            },
        }
    }

    fn compute_window_dimensions(&self) -> (i32, i32) {
        let dpi = self.dpi_scale;
        let base_sz = self.base_icon_px();
        let n = self.items.len().max(1) as f32;
        let pad_major = s(12.0, dpi);
        let gap = s(7.0, dpi);
        let div_gap = s(16.0, dpi);
        let expand_headroom = s(110.0, dpi); // extra room so pill dynamically widens smoothly!
        let rest_len = pad_major * 2.0 + n * base_sz + (n - 1.0).max(0.0) * gap + div_gap;
        let total_major = (rest_len + expand_headroom + self.shadow_pad_px() * 2.0).round() as i32;
        let pill_thickness = base_sz + s(20.0, dpi);
        let total_minor = (pill_thickness + self.headroom_px() + self.shadow_pad_px()).round() as i32;
        let mon = get_primary_monitor_info();

        if self.is_vertical() {
            let max_h = (mon.height - s(56.0, dpi) as i32).max(280);
            (total_minor, total_major.min(max_h))
        } else {
            let max_w = (mon.width - 16).max(340);
            (total_major.min(max_w), total_minor)
        }
    }

    fn slot_screen_center(&self, idx: usize) -> (i32, i32) {
        let (pill, centers, _, _) = self.compute_dynamic_layout();
        let pos = centers.get(idx).copied().unwrap_or_else(|| {
            if self.is_vertical() {
                (pill.top + pill.bottom) * 0.5
            } else {
                (pill.left + pill.right) * 0.5
            }
        });
        if self.is_vertical() {
            let cx = ((pill.left + pill.right) * 0.5).round() as i32;
            (self.win_x + cx, self.win_y + pos.round() as i32)
        } else {
            let cy = ((pill.top + pill.bottom) * 0.5).round() as i32;
            (self.win_x + pos.round() as i32, self.win_y + cy)
        }
    }

    fn target_screen_center_for_hwnd(&self, target: HWND) -> (i32, i32) {
        let raw = target.0 as isize;
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(target, Some(&mut pid));
        }
        if pid == unsafe { GetCurrentProcessId() } {
            if let Some(idx) = self
                .items
                .iter()
                .position(|it| it.kind == DockItemKind::GlassForgeStudio)
            {
                return self.slot_screen_center(idx);
            }
        }
        if let Some(idx) = self.items.iter().position(|it| it.hwnd == Some(raw)) {
            self.slot_screen_center(idx)
        } else {
            (
                (self.pill_screen.left + self.pill_screen.right) / 2,
                (self.pill_screen.top + self.pill_screen.bottom) / 2,
            )
        }
    }

    fn peek_for_animation(&mut self, hwnd: HWND) {
        if self.config.dock_autohide != 0 {
            let dur_ticks = ((self.config.minimize_duration_ms.clamp(240, 800) + 420) / 16).max(36);
            self.startup_peek_ticks = self.startup_peek_ticks.max(dur_ticks);
            self.autohide_target_visible = true;
            self.autohide_progress = 1.0;
            self.present_frame(hwnd);
        }
    }

    fn reposition_window(&mut self, hwnd: HWND) {
        let (w, h) = self.compute_window_dimensions();
        let mon = get_primary_monitor_info();
        let dpi = self.dpi_scale;
        let edge_gap = s(10.0, dpi) as i32;
        let sp = self.shadow_pad_px() as i32;
        let top_bar_offset = if self.config.enable_menubar != 0 {
            compute_tahoe_menubar_height(dpi)
        } else {
            0
        };

        let (x, y) = match self.config.dock_position {
            DOCK_POS_LEFT => (
                mon.full_rect.left + edge_gap - sp,
                mon.full_rect.top + top_bar_offset + (mon.height - top_bar_offset - h) / 2,
            ),
            DOCK_POS_RIGHT => (
                mon.full_rect.right - w - edge_gap + sp,
                mon.full_rect.top + top_bar_offset + (mon.height - top_bar_offset - h) / 2,
            ),
            _ => (
                mon.full_rect.left + (mon.width - w) / 2,
                mon.full_rect.bottom - h - edge_gap + sp,
            ),
        };

        self.win_x = x;
        self.win_y = y;
        self.win_w = w;
        self.win_h = h;
        self.present_frame(hwnd);
    }

    fn slide_offset(&self) -> (i32, i32) {
        let p = self.autohide_progress.clamp(0.0, 1.0);
        let hidden = 1.0 - p;
        let travel = self.base_icon_px() + s(40.0, self.dpi_scale);
        match self.config.dock_position {
            DOCK_POS_LEFT => (-(travel * hidden).round() as i32, 0),
            DOCK_POS_RIGHT => ((travel * hidden).round() as i32, 0),
            _ => (0, (travel * hidden).round() as i32),
        }
    }

    fn sync_backdrop_window(&mut self, dock_hwnd: HWND, visible: bool, dx: i32, dy: i32) {
        if self.backdrop_hwnd.is_invalid() {
            return;
        }
        unsafe {
            if !visible {
                let _ = ShowWindow(self.backdrop_hwnd, SW_HIDE);
                return;
            }
            let dpi = self.dpi_scale;
            // Inset 1.5px inside our smooth anti-aliased Liquid Glass pill rim so zero jagged corners ever peek out!
            let inset = (1.5 * dpi).round() as i32;
            let bx = self.win_x + dx + self.pill_local.left.round() as i32 + inset;
            let by = self.win_y + dy + self.pill_local.top.round() as i32 + inset;
            let bw = ((self.pill_local.right - self.pill_local.left).round() as i32 - inset * 2).max(16);
            let bh = ((self.pill_local.bottom - self.pill_local.top).round() as i32 - inset * 2).max(16);

            let pill_r = (s((self.config.corner_radius as f32 + 3.0).clamp(16.0, 26.0), dpi) as i32 - inset).max(8);
            let rgn = CreateRoundRectRgn(0, 0, bw + 1, bh + 1, pill_r * 2, pill_r * 2);
            let _ = SetWindowRgn(self.backdrop_hwnd, rgn, true);
            apply_overlay_acrylic(self.backdrop_hwnd, &self.config, 0.24, true);
            let _ = SetWindowPos(self.backdrop_hwnd, dock_hwnd, bx, by, bw, bh, SWP_NOACTIVATE);
            if !IsWindowVisible(self.backdrop_hwnd).as_bool() {
                let _ = ShowWindow(self.backdrop_hwnd, SW_SHOWNOACTIVATE);
            }
        }
    }

    fn present_frame(&mut self, hwnd: HWND) {
        let p = self.autohide_progress.clamp(0.0, 1.0);
        if p <= 0.02 {
            unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            self.sync_backdrop_window(hwnd, false, 0, 0);
            return;
        }

        let (dx, dy) = self.slide_offset();
        let (pill, centers, sizes, divider_pos) = self.compute_dynamic_layout();
        self.pill_local = pill;
        self.pill_screen = RECT {
            left: self.win_x + dx + pill.left.round() as i32,
            top: self.win_y + dy + pill.top.round() as i32,
            right: self.win_x + dx + pill.right.round() as i32,
            bottom: self.win_y + dy + pill.bottom.round() as i32,
        };

        let alpha_u8 = (p * 255.0).round().clamp(16.0, 255.0) as u8;
        paint_dock_layered(self, hwnd, self.win_x + dx, self.win_y + dy, alpha_u8, pill, &centers, &sizes, divider_pos);

        unsafe {
            if !IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                self.win_x + dx,
                self.win_y + dy,
                self.win_w,
                self.win_h,
                SWP_NOACTIVATE,
            );
        }
        self.sync_backdrop_window(hwnd, p > 0.25, dx, dy);
    }

    fn refresh_items(&mut self, hwnd: HWND) {
        let new_items = build_dock_items(&mut self.icon_cache);
        let structure_changed = new_items.len() != self.items.len()
            || new_items
                .iter()
                .zip(self.items.iter())
                .any(|(a, b)| a.id != b.id || a.is_running != b.is_running);

        if structure_changed {
            self.items = new_items;
            self.scales.resize(self.items.len(), 1.0);
            self.bounces.resize(self.items.len(), None);
            self.reposition_window(hwnd);
        }
        for it in &self.items {
            if let Some(raw) = it.hwnd {
                record_window_rect(HWND(raw as *mut _));
            }
        }
        let fg = unsafe { GetForegroundWindow() };
        if !fg.is_invalid() && is_animatable_minimize_window(fg) {
            record_window_rect(fg);
        }
    }

    fn sync_autohide(&mut self, hwnd: HWND) {
        if self.config.dock_autohide == 0 {
            self.autohide_target_visible = true;
            if self.autohide_progress < 1.0 {
                self.autohide_progress = 1.0;
                self.present_frame(hwnd);
            }
            return;
        }

        let mut pt = POINT::default();
        let has_cursor = unsafe { GetCursorPos(&mut pt).is_ok() };
        let mon = get_primary_monitor_info();
        let dpi = self.dpi_scale;
        let trigger = s(10.0, dpi) as i32;
        let keep_band = s(28.0, dpi) as i32;

        let near_edge = has_cursor
            && match self.config.dock_position {
                DOCK_POS_LEFT => pt.x <= mon.full_rect.left + trigger,
                DOCK_POS_RIGHT => pt.x >= mon.full_rect.right - trigger,
                _ => pt.y >= mon.full_rect.bottom - trigger,
            };
        let inside_dock = has_cursor
            && pt.x >= self.pill_screen.left - keep_band
            && pt.x <= self.pill_screen.right + keep_band
            && pt.y >= self.pill_screen.top - keep_band
            && pt.y <= self.pill_screen.bottom + keep_band;

        if self.startup_peek_ticks > 0 {
            self.startup_peek_ticks -= 1;
            self.autohide_target_visible = true;
        } else if near_edge {
            if self.autohide_progress > 0.05 || !is_popup_menu_active() {
                self.autohide_target_visible = true;
            }
        } else if !inside_dock {
            self.autohide_target_visible = false;
        }

        let target = if self.autohide_target_visible { 1.0 } else { 0.0 };
        if (self.autohide_progress - target).abs() > 0.008 {
            self.autohide_progress += (target - self.autohide_progress) * 0.26;
            if (self.autohide_progress - target).abs() <= 0.015 {
                self.autohide_progress = target;
            }
            self.present_frame(hwnd);
        } else if self.autohide_progress <= 0.01 {
            if let Some(tip) = &self.tooltip {
                tip.hide();
            }
        }
    }
}

fn is_animatable_minimize_window(hwnd: HWND) -> bool {
    let class = get_window_class_name(hwnd);
    if is_excluded_window_class(&class) {
        return false;
    }
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == GetCurrentProcessId() {
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
            let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
            let has_owner = GetWindow(hwnd, GW_OWNER)
                .map(|o| !o.is_invalid())
                .unwrap_or(false);
            return !has_popup_or_overlay_styles(style, ex_style, has_owner);
        }
    }
    is_normal_app_window(hwnd, true)
}

unsafe extern "system" fn dock_win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    target_hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    if id_object != OBJID_WINDOW.0 || id_child != 0 || target_hwnd.is_invalid() {
        return;
    }
    if event == EVENT_SYSTEM_FOREGROUND {
        if is_animatable_minimize_window(target_hwnd) {
            record_window_rect(target_hwnd);
        }
        return;
    }

    if event == EVENT_SYSTEM_MINIMIZESTART {
        if is_self_triggered(target_hwnd) || !is_animatable_minimize_window(target_hwnd) {
            return;
        }
        let raw_dock = ACTIVE_DOCK_HWND.load(Ordering::Relaxed);
        if raw_dock == 0 {
            return;
        }
        let dock_hwnd = HWND(raw_dock as *mut _);
        if !IsWindow(dock_hwnd).as_bool() {
            return;
        }
        let ptr = GetWindowLongPtrW(dock_hwnd, GWLP_USERDATA) as *mut DockState;
        if ptr.is_null() {
            return;
        }
        let st = &mut *ptr;
        if (st.config.dock_hook_mask & 0b0010) == 0 {
            return;
        }
        st.peek_for_animation(dock_hwnd);
        let (tx, ty) = st.target_screen_center_for_hwnd(target_hwnd);
        animate_minimize_window(target_hwnd, tx, ty, st.config, false);
    }
}

pub fn run_dock_loop(initial_config: GlassConfig, hwnd_tx: std::sync::mpsc::Sender<isize>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Ok(hmod) = GetModuleHandleW(None) else {
            let _ = hwnd_tx.send(0);
            CoUninitialize();
            return;
        };
        let hinst: HINSTANCE = hmod.into();

        DOCK_CLASS_REG.get_or_init(|| {
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(dock_wnd_proc),
                hInstance: hinst,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: DOCK_CLASS,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);
        });
        BACKDROP_CLASS_REG.get_or_init(|| {
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(backdrop_wnd_proc),
                hInstance: hinst,
                lpszClassName: BACKDROP_CLASS,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);
        });

        let mon = get_primary_monitor_info();
        let dpi = mon.dpi_scale.clamp(1.0, 2.5);

        let backdrop_hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
            BACKDROP_CLASS,
            w!("GlassForge Dock Blur"),
            WS_POPUP,
            0,
            0,
            400,
            64,
            None,
            None,
            hinst,
            None,
        )
        .unwrap_or_default();

        let Ok(hwnd) = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            DOCK_CLASS,
            w!("GlassForge Tahoe Dock"),
            WS_POPUP,
            0,
            0,
            540,
            s(124.0, dpi) as i32,
            None,
            None,
            hinst,
            None,
        ) else {
            if !backdrop_hwnd.is_invalid() {
                let _ = DestroyWindow(backdrop_hwnd);
            }
            let _ = hwnd_tx.send(0);
            CoUninitialize();
            return;
        };

        let tooltip = DockTooltip::new(initial_config, dpi);
        let boxed = Box::new(DockState {
            config: initial_config,
            dpi_scale: dpi,
            backdrop_hwnd,
            items: Vec::new(),
            icon_cache: IconCache::default(),
            scales: Vec::new(),
            bounces: Vec::new(),
            mouse_axis: None,
            hovered_idx: None,
            tracking_mouse: false,
            animating: false,
            autohide_target_visible: true,
            autohide_progress: 1.0,
            startup_peek_ticks: 90,
            canvas: GlassCanvas::new().ok(),
            tooltip,
            win_x: 0,
            win_y: 0,
            win_w: 540,
            win_h: s(124.0, dpi) as i32,
            pill_local: D2D_RECT_F::default(),
            pill_screen: RECT::default(),
        });

        let raw_ptr = Box::into_raw(boxed);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw_ptr as isize);
        ACTIVE_DOCK_HWND.store(hwnd.0 as isize, Ordering::SeqCst);

        let hook_flags = WINEVENT_OUTOFCONTEXT;
        let h_fg = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(dock_win_event_proc),
            0,
            0,
            hook_flags,
        );
        let h_min = SetWinEventHook(
            EVENT_SYSTEM_MINIMIZESTART,
            EVENT_SYSTEM_MINIMIZESTART,
            None,
            Some(dock_win_event_proc),
            0,
            0,
            hook_flags,
        );

        let _ = hwnd_tx.send(hwnd.0 as isize);
        let _ = PostMessageW(hwnd, WM_DOCK_INIT, WPARAM(0), LPARAM(0));

        let mut msg = windows::Win32::UI::WindowsAndMessaging::MSG::default();
        while windows::Win32::UI::WindowsAndMessaging::GetMessageW(&mut msg, HWND::default(), 0, 0)
            .as_bool()
        {
            let _ = windows::Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
            windows::Win32::UI::WindowsAndMessaging::DispatchMessageW(&msg);
        }

        if !h_fg.is_invalid() {
            let _ = UnhookWinEvent(h_fg);
        }
        if !h_min.is_invalid() {
            let _ = UnhookWinEvent(h_min);
        }
        if !backdrop_hwnd.is_invalid() {
            let _ = DestroyWindow(backdrop_hwnd);
        }
        ACTIVE_DOCK_HWND.store(0, Ordering::SeqCst);

        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        drop(Box::from_raw(raw_ptr));
        CoUninitialize();
    }
}

fn draw_fallback_glyph(
    canvas: &GlassCanvas,
    glyph: u8,
    cx: f32,
    cy: f32,
    sz: f32,
    fg_r: f32,
    fg_g: f32,
    fg_b: f32,
    dpi: f32,
) {
    let Ok(brush) = canvas.solid_brush(fg_r, fg_g, fg_b, 0.96) else {
        return;
    };
    let half = sz * 0.28;
    unsafe {
        match glyph {
            1 => {
                let body = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: cx - half,
                        top: cy - half * 0.65,
                        right: cx + half,
                        bottom: cy + half * 0.78,
                    },
                    radiusX: s(3.0, dpi),
                    radiusY: s(3.0, dpi),
                };
                let tab = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: cx - half,
                        top: cy - half * 0.92,
                        right: cx - half * 0.05,
                        bottom: cy - half * 0.45,
                    },
                    radiusX: s(2.0, dpi),
                    radiusY: s(2.0, dpi),
                };
                canvas.rt.FillRoundedRectangle(&tab, &brush);
                canvas.rt.DrawRoundedRectangle(&body, &brush, 1.8 * dpi, None);
            }
            2 => {
                canvas.rt.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F { x: cx, y: cy },
                        radiusX: half,
                        radiusY: half,
                    },
                    &brush,
                    1.7 * dpi,
                    None,
                );
                canvas.rt.DrawLine(
                    D2D_POINT_2F { x: cx - half * 0.45, y: cy + half * 0.45 },
                    D2D_POINT_2F { x: cx + half * 0.45, y: cy - half * 0.45 },
                    &brush,
                    1.8 * dpi,
                    None,
                );
            }
            3 => {
                canvas.rt.DrawLine(
                    D2D_POINT_2F { x: cx - half * 0.75, y: cy - half * 0.45 },
                    D2D_POINT_2F { x: cx - half * 0.15, y: cy },
                    &brush,
                    1.9 * dpi,
                    None,
                );
                canvas.rt.DrawLine(
                    D2D_POINT_2F { x: cx - half * 0.75, y: cy + half * 0.45 },
                    D2D_POINT_2F { x: cx - half * 0.15, y: cy },
                    &brush,
                    1.9 * dpi,
                    None,
                );
                canvas.rt.DrawLine(
                    D2D_POINT_2F { x: cx + half * 0.05, y: cy + half * 0.42 },
                    D2D_POINT_2F { x: cx + half * 0.75, y: cy + half * 0.42 },
                    &brush,
                    1.9 * dpi,
                    None,
                );
            }
            6 => {
                let stroke = 1.75 * dpi;
                let w = half * 0.96;
                let h_top = half * 0.42;
                let top_y = cy - half * 0.44;
                let p_n = D2D_POINT_2F { x: cx, y: top_y - h_top };
                let p_e = D2D_POINT_2F { x: cx + w, y: top_y };
                let p_s = D2D_POINT_2F { x: cx, y: top_y + h_top };
                let p_w = D2D_POINT_2F { x: cx - w, y: top_y };
                canvas.rt.DrawLine(p_n, p_e, &brush, stroke, None);
                canvas.rt.DrawLine(p_e, p_s, &brush, stroke, None);
                canvas.rt.DrawLine(p_s, p_w, &brush, stroke, None);
                canvas.rt.DrawLine(p_w, p_n, &brush, stroke, None);
                for dy in [half * 0.34, half * 0.70] {
                    let l = D2D_POINT_2F { x: cx - w, y: top_y + dy };
                    let m = D2D_POINT_2F { x: cx, y: top_y + dy + h_top };
                    let r = D2D_POINT_2F { x: cx + w, y: top_y + dy };
                    canvas.rt.DrawLine(l, m, &brush, stroke, None);
                    canvas.rt.DrawLine(m, r, &brush, stroke, None);
                }
            }
            7 => {
                canvas.rt.DrawLine(
                    D2D_POINT_2F { x: cx - half * 0.85, y: cy - half * 0.55 },
                    D2D_POINT_2F { x: cx + half * 0.85, y: cy - half * 0.55 },
                    &brush,
                    1.7 * dpi,
                    None,
                );
                let bin = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: cx - half * 0.68,
                        top: cy - half * 0.52,
                        right: cx + half * 0.68,
                        bottom: cy + half * 0.85,
                    },
                    radiusX: s(2.5, dpi),
                    radiusY: s(2.5, dpi),
                };
                canvas.rt.DrawRoundedRectangle(&bin, &brush, 1.6 * dpi, None);
            }
            _ => {
                canvas.rt.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F { x: cx, y: cy },
                        radiusX: half * 0.78,
                        radiusY: half * 0.78,
                    },
                    &brush,
                    2.0 * dpi,
                    None,
                );
            }
        }
    }
}

fn bounce_offset(started: Option<Instant>, dpi: f32) -> f32 {
    let Some(t0) = started else {
        return 0.0;
    };
    let elapsed = t0.elapsed().as_secs_f32();
    if elapsed >= 0.96 {
        return 0.0;
    }
    // 3 damped parabolic macOS Dock launch hops
    let phase = (elapsed / 0.32) * std::f32::consts::PI;
    let hop = phase.sin().abs();
    let decay = (1.0 - elapsed / 0.96).powf(1.3);
    hop * decay * s(20.0, dpi)
}

#[allow(clippy::too_many_arguments)]
fn paint_dock_layered(
    st: &mut DockState,
    hwnd: HWND,
    screen_x: i32,
    screen_y: i32,
    master_alpha: u8,
    pill: D2D_RECT_F,
    centers: &[f32],
    sizes: &[f32],
    divider_pos: f32,
) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let dpi = st.dpi_scale;
    let vertical = st.is_vertical();
    let div_idx = st.divider_index();
    let base_sz = st.base_icon_px();

    let Some(canvas) = st.canvas.as_mut() else {
        return;
    };
    if !canvas.begin_draw(w, h) {
        return;
    }

    let is_dark = st.config.effective_is_dark();
    let (acc_r, acc_g, acc_b) = st.config.accent_rgb_f(false);
    let (acc_hi_r, acc_hi_g, acc_hi_b) = st.config.accent_rgb_f(true);
    let acc_u8 = st.config.accent_rgb();
    let pill_r = s((st.config.corner_radius as f32 + 3.0).clamp(16.0, 26.0), dpi);

    // 1. Soft outer ambient shadow + ultra-luminous macOS Tahoe 26 Liquid Glass capsule (`frame_01..28`)
    canvas.draw_soft_shadow(pill, pill_r, dpi, 1.0);
    canvas.draw_liquid_glass_panel(pill, pill_r, &st.config, 0.48);

    // 2. Delicate vertical/horizontal glass divider separating apps from GlassForge & Trash
    if div_idx < st.items.len() {
        let div_alpha = if is_dark { 0.30 } else { 0.48 };
        if let Ok(div_brush) = canvas.solid_brush(1.0, 1.0, 1.0, div_alpha) {
            unsafe {
                if vertical {
                    canvas.rt.DrawLine(
                        D2D_POINT_2F { x: pill.left + s(11.0, dpi), y: divider_pos },
                        D2D_POINT_2F { x: pill.right - s(11.0, dpi), y: divider_pos },
                        &div_brush,
                        1.15 * dpi,
                        None,
                    );
                } else {
                    canvas.rt.DrawLine(
                        D2D_POINT_2F { x: divider_pos, y: pill.top + s(11.0, dpi) },
                        D2D_POINT_2F { x: divider_pos, y: pill.bottom - s(11.0, dpi) },
                        &div_brush,
                        1.15 * dpi,
                        None,
                    );
                }
            }
        }
    }

    let style = st.config.icon_style;

    for (idx, item) in st.items.iter().enumerate() {
        let pos = centers[idx];
        let sz = sizes[idx];
        let extra = (sz - base_sz).max(0.0);
        let hop = bounce_offset(st.bounces.get(idx).copied().flatten(), dpi);

        // Anchor icons cleanly along the Dock baseline so magnified & bouncing icons pop UP above the glass rim!
        let (cx, cy) = match st.config.dock_position {
            DOCK_POS_LEFT => (
                (pill.left + pill.right) * 0.5 + extra * 0.42 + hop,
                pos,
            ),
            DOCK_POS_RIGHT => (
                (pill.left + pill.right) * 0.5 - extra * 0.42 - hop,
                pos,
            ),
            _ => (
                pos,
                (pill.top + pill.bottom) * 0.5 - s(2.0, dpi) - extra * 0.46 - hop,
            ),
        };

        let half = sz * 0.5;
        let tile_rect = D2D_RECT_F {
            left: cx - half,
            top: cy - half,
            right: cx + half,
            bottom: cy + half,
        };
        let tile_r = (sz * 0.23).clamp(s(8.0, dpi), s(16.0, dpi));
        let tile_rr = D2D1_ROUNDED_RECT {
            rect: tile_rect,
            radiusX: tile_r,
            radiusY: tile_r,
        };

        let is_studio = item.kind == DockItemKind::GlassForgeStudio;
        let is_trash = item.kind == DockItemKind::Trash;
        let is_hovered = st.hovered_idx == Some(idx);

        // Soft icon shadow underneath squircle
        canvas.draw_soft_shadow(tile_rect, tile_r, dpi, if is_hovered { 0.95 } else { 0.55 });

        // 4 Authentic macOS Tahoe 26 Icon Styles (`frame_01`, `frame_15`, `t_240.0s`, `t_250.0s`)
        let tile_brush = if is_studio {
            canvas.solid_brush(acc_r, acc_g, acc_b, if is_hovered { 0.98 } else { 0.92 })
        } else if is_trash {
            match style {
                ICON_STYLE_DARK => canvas.solid_brush(0.13, 0.14, 0.17, 0.92),
                ICON_STYLE_CLEAR => canvas.solid_brush(1.0, 1.0, 1.0, if is_dark { 0.16 } else { 0.34 }),
                ICON_STYLE_TINTED => canvas.solid_brush(acc_r * 0.25, acc_g * 0.28, acc_b * 0.34, 0.84),
                _ => canvas.solid_brush(0.84, 0.87, 0.91, 0.92),
            }
        } else {
            match style {
                ICON_STYLE_DARK => {
                    // Obsidian dark charcoal squircle (`frame_15_236.7s.png`)
                    canvas.solid_brush(0.11, 0.12, 0.15, if is_hovered { 0.97 } else { 0.92 })
                }
                ICON_STYLE_CLEAR => {
                    // Crystal frosted Liquid Glass squircle (`t_240.0s.png` & `b_242.5s.png`)
                    if is_dark {
                        canvas.solid_brush(0.14, 0.18, 0.24, if is_hovered { 0.52 } else { 0.36 })
                    } else {
                        canvas.solid_brush(0.94, 0.97, 1.0, if is_hovered { 0.48 } else { 0.30 })
                    }
                }
                ICON_STYLE_TINTED => {
                    // Deep translucent accent-tinted Liquid Glass squircle (`t_250.0s.png`)
                    canvas.solid_brush(
                        acc_r * 0.22 + 0.04,
                        acc_g * 0.24 + 0.05,
                        acc_b * 0.28 + 0.06,
                        if is_hovered { 0.90 } else { 0.78 },
                    )
                }
                _ => {
                    // Authentic macOS Tahoe 26 Default squircle: clean luminous white glass card
                    // that lets real Windows app icon colors shine naturally!
                    if is_dark {
                        canvas.solid_brush(0.20, 0.22, 0.26, if is_hovered { 0.92 } else { 0.84 })
                    } else {
                        canvas.solid_brush(0.98, 0.99, 1.0, if is_hovered { 0.96 } else { 0.90 })
                    }
                }
            }
        };

        if let Ok(tb) = tile_brush {
            unsafe {
                canvas.rt.FillRoundedRectangle(&tile_rr, &tb);
            }
        }

        // Curved specular top highlight inside every squircle
        let sheen_a = match style {
            ICON_STYLE_CLEAR => 0.52,
            ICON_STYLE_TINTED => 0.32,
            ICON_STYLE_DARK => 0.20,
            _ => if is_studio { 0.34 } else { 0.42 },
        };
        let sheen_stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: sheen_a },
            },
            D2D1_GRADIENT_STOP {
                position: 0.46,
                color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 0.0 },
            },
        ];
        if let Ok(grad) = canvas.vertical_gradient(tile_rect.top, tile_rect.bottom, &sheen_stops) {
            unsafe {
                canvas.rt.FillRoundedRectangle(&tile_rr, &grad);
            }
        }

        // Crisp Tahoe glass squircle rim
        let rim_a = if is_hovered {
            0.84
        } else if style == ICON_STYLE_CLEAR {
            0.72
        } else if style == ICON_STYLE_DARK || style == ICON_STYLE_TINTED {
            0.34
        } else {
            0.62
        };
        if let Ok(rim_brush) = canvas.solid_brush(1.0, 1.0, 1.0, rim_a) {
            unsafe {
                canvas.rt.DrawRoundedRectangle(&tile_rr, &rim_brush, 1.05, None);
            }
        }

        let mut drew_bitmap = false;
        if !is_studio && !is_trash {
            if let Some(raw_bgra) = &item.icon_bgra {
                let processed = match style {
                    ICON_STYLE_DARK => convert_bgra_to_dark_icon(raw_bgra),
                    ICON_STYLE_CLEAR => convert_bgra_to_clear_glass(raw_bgra, is_dark),
                    ICON_STYLE_TINTED => convert_bgra_to_tinted_glass(raw_bgra, acc_u8, is_dark),
                    _ => raw_bgra.clone(),
                };
                if let Some(bmp) = canvas.create_bitmap_from_bgra(
                    item.icon_size,
                    item.icon_size,
                    &processed,
                ) {
                    let pad = sz * 0.15;
                    let dst = D2D_RECT_F {
                        left: tile_rect.left + pad,
                        top: tile_rect.top + pad,
                        right: tile_rect.right - pad,
                        bottom: tile_rect.bottom - pad,
                    };
                    unsafe {
                        canvas.rt.DrawBitmap(
                            &bmp,
                            Some(&dst),
                            1.0,
                            D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                            None,
                        );
                    }
                    drew_bitmap = true;
                }
            }
        }

        if !drew_bitmap {
            let (gr, gg, gb) = if is_studio {
                (1.0, 1.0, 1.0)
            } else if style == ICON_STYLE_TINTED {
                (acc_hi_r, acc_hi_g, acc_hi_b)
            } else if style == ICON_STYLE_DARK || style == ICON_STYLE_CLEAR {
                (0.95, 0.97, 1.0)
            } else if is_trash {
                (0.28, 0.32, 0.38)
            } else {
                (acc_r, acc_g, acc_b)
            };
            draw_fallback_glyph(canvas, item.fallback_glyph, cx, cy, sz, gr, gg, gb, dpi);
        }

        // Authentic Tahoe 26 subtle running indicator dot tucked cleanly near the outer glass edge
        if item.is_running {
            let dot_col = if is_dark {
                (1.0, 1.0, 1.0, 0.88)
            } else {
                (0.10, 0.14, 0.22, 0.72)
            };
            if let Ok(db) = canvas.solid_brush(dot_col.0, dot_col.1, dot_col.2, dot_col.3) {
                let dot_pt = match st.config.dock_position {
                    DOCK_POS_LEFT => D2D_POINT_2F { x: pill.left + s(4.5, dpi), y: pos },
                    DOCK_POS_RIGHT => D2D_POINT_2F { x: pill.right - s(4.5, dpi), y: pos },
                    _ => D2D_POINT_2F { x: pos, y: pill.bottom - s(4.5, dpi) },
                };
                unsafe {
                    canvas.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: dot_pt,
                            radiusX: s(2.1, dpi),
                            radiusY: s(2.1, dpi),
                        },
                        &db,
                    );
                }
            }
        }
    }

    canvas.end_draw_layered(hwnd, screen_x, screen_y, master_alpha);
}

fn step_dock_animations(hwnd: HWND, st: &mut DockState) {
    let (_, centers, _, _) = st.compute_dynamic_layout();
    let influence_radius = s(118.0, st.dpi_scale);
    let max_boost = if st.config.dock_magnification != 0 {
        ((st.config.dock_wave_scale_pct.clamp(110, 175) as f32 / 100.0) - 1.0).min(0.75)
    } else {
        0.0
    };
    let mut still_moving = false;

    for (i, center_pos) in centers.iter().enumerate() {
        let target = if let Some(mpos) = st.mouse_axis {
            if max_boost > 0.001 {
                let dist = (mpos - *center_pos).abs();
                if dist < influence_radius {
                    let t = (dist / influence_radius) * std::f32::consts::FRAC_PI_2;
                    1.0 + max_boost * t.cos().powi(2)
                } else {
                    1.0
                }
            } else {
                1.0
            }
        } else {
            1.0
        };

        let cur = st.scales.get(i).copied().unwrap_or(1.0);
        let next = cur + (target - cur) * 0.28;
        if (next - target).abs() > 0.004 {
            still_moving = true;
            st.scales[i] = next;
        } else {
            st.scales[i] = target;
        }
    }

    // Track active launch bounce animations
    for b in &mut st.bounces {
        if let Some(t0) = *b {
            if t0.elapsed().as_secs_f32() < 0.96 {
                still_moving = true;
            } else {
                *b = None;
            }
        }
    }

    st.present_frame(hwnd);

    // Keep tooltip smoothly centered over dynamically widening/magnifying hovered slot
    if let Some(idx) = st.hovered_idx {
        let (ax, ay) = st.slot_screen_center(idx);
        if let (Some(item), Some(tip)) = (st.items.get(idx), &st.tooltip) {
            tip.show_anchored(&item.label, ax, ay, st.pill_screen, st.config);
        }
    }

    if !still_moving && st.mouse_axis.is_none() && st.animating {
        st.animating = false;
        unsafe {
            let _ = KillTimer(hwnd, TIMER_ANIM);
        }
    }
}

fn show_dock_context_menu(
    hwnd: HWND,
    st: &DockState,
    idx: Option<usize>,
    client_x: i32,
    client_y: i32,
) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        if let Some(i) = idx {
            if let Some(item) = st.items.get(i) {
                let open_lbl: Vec<u16> = format!("Open {}\0", item.label).encode_utf16().collect();
                let _ = AppendMenuW(menu, MF_STRING, 1, PCWSTR(open_lbl.as_ptr()));
                if item.hwnd.is_some() {
                    let _ = AppendMenuW(menu, MF_STRING, 2, w!("Close Window"));
                }
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
            }
        }

        let styles = [
            (10, "Icon Style: Default", ICON_STYLE_DEFAULT),
            (11, "Icon Style: Dark", ICON_STYLE_DARK),
            (12, "Icon Style: Clear Glass", ICON_STYLE_CLEAR),
            (13, "Icon Style: Tinted", ICON_STYLE_TINTED),
        ];
        for (cmd, lbl, id) in styles {
            let mut wlbl: Vec<u16> = lbl.encode_utf16().collect();
            wlbl.push(0);
            let flags = if st.config.icon_style == id {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING
            };
            let _ = AppendMenuW(menu, flags, cmd, PCWSTR(wlbl.as_ptr()));
        }

        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let ah_flags = if st.config.dock_autohide != 0 {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let _ = AppendMenuW(menu, ah_flags, 14, w!("Automatically Hide and Show Dock"));
        let _ = AppendMenuW(
            menu,
            if st.config.dock_position == DOCK_POS_BOTTOM { MF_STRING | MF_CHECKED } else { MF_STRING },
            15,
            w!("Position: Bottom"),
        );
        let _ = AppendMenuW(
            menu,
            if st.config.dock_position == DOCK_POS_LEFT { MF_STRING | MF_CHECKED } else { MF_STRING },
            16,
            w!("Position: Left"),
        );
        let _ = AppendMenuW(
            menu,
            if st.config.dock_position == DOCK_POS_RIGHT { MF_STRING | MF_CHECKED } else { MF_STRING },
            17,
            w!("Position: Right"),
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_STRING, 19, w!("Open GlassForge Workbench"));
        let _ = AppendMenuW(menu, MF_STRING, 20, w!("Restore Windows 11 Taskbar"));
        let _ = AppendMenuW(menu, MF_STRING, 21, w!("Quit GlassForge"));

        let mut pt = POINT {
            x: client_x,
            y: client_y,
        };
        let _ = ClientToScreen(hwnd, &mut pt);
        if let Some(tip) = &st.tooltip {
            tip.hide();
        }
        let _ = SetForegroundWindow(hwnd);

        let cmd = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
            pt.x,
            pt.y - 6,
            0,
            hwnd,
            None,
        )
        .0 as u32;
        let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);

        match cmd {
            1 => {
                if let Some(i) = idx {
                    if let Some(item) = st.items.get(i) {
                        if item.kind == DockItemKind::GlassForgeStudio {
                            dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0);
                        } else {
                            let (tx, ty) = st.slot_screen_center(i);
                            activate_or_launch_animated(item, tx, ty, st.config);
                        }
                    }
                }
            }
            2 => {
                if let Some(item) = idx.and_then(|i| st.items.get(i)) {
                    close_item_window(item);
                }
            }
            10 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_DEFAULT),
            11 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_DARK),
            12 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_CLEAR),
            13 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_TINTED),
            14 => dispatch_host_action(HOST_ACTION_TOGGLE_DOCK_AUTOHIDE, 0),
            15 => dispatch_host_action(HOST_ACTION_SET_DOCK_POSITION, DOCK_POS_BOTTOM),
            16 => dispatch_host_action(HOST_ACTION_SET_DOCK_POSITION, DOCK_POS_LEFT),
            17 => dispatch_host_action(HOST_ACTION_SET_DOCK_POSITION, DOCK_POS_RIGHT),
            19 => dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0),
            20 => dispatch_host_action(HOST_ACTION_RESTORE_SHELL, 0),
            21 => dispatch_host_action(HOST_ACTION_QUIT_APP, 0),
            _ => {}
        }
    }
}

fn find_hovered_slot(st: &DockState, mx: f32, my: f32) -> Option<usize> {
    let (pill, centers, sizes, _) = st.compute_dynamic_layout();
    // Gate hit test near the pill + upward magnified headroom so empty corners ignore stray hits
    let pad = s(22.0, st.dpi_scale);
    let hit_ok = match st.config.dock_position {
        DOCK_POS_LEFT => mx >= pill.left - s(4.0, st.dpi_scale) && mx <= pill.right + pad,
        DOCK_POS_RIGHT => mx >= pill.left - pad && mx <= pill.right + s(4.0, st.dpi_scale),
        _ => my >= pill.top - pad && my <= pill.bottom + s(4.0, st.dpi_scale),
    };
    if !hit_ok {
        return None;
    }
    let axis = if st.is_vertical() { my } else { mx };
    centers
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| (axis - **a).abs().total_cmp(&(axis - **b).abs()))
        .and_then(|(i, c)| {
            let half = sizes.get(i).copied().unwrap_or(st.base_icon_px()) * 0.58;
            if (axis - *c).abs() <= half {
                Some(i)
            } else {
                None
            }
        })
}

unsafe extern "system" fn dock_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DockState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_DOCK_INIT => {
            st.items = build_dock_items(&mut st.icon_cache);
            for it in &st.items {
                if let Some(raw) = it.hwnd {
                    record_window_rect(HWND(raw as *mut _));
                }
            }
            st.scales = vec![1.0f32; st.items.len()];
            st.bounces = vec![None; st.items.len()];
            st.autohide_target_visible = true;
            st.autohide_progress = 1.0;
            st.startup_peek_ticks = if st.config.dock_autohide != 0 { 160 } else { 0 };
            st.reposition_window(hwnd);
            let _ = SetTimer(hwnd, TIMER_APPS, 950, None);
            let _ = SetTimer(hwnd, TIMER_AUTOHIDE, 16, None);
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_APPS {
                st.refresh_items(hwnd);
            } else if wparam.0 == TIMER_ANIM {
                step_dock_animations(hwnd, st);
            } else if wparam.0 == TIMER_AUTOHIDE {
                st.sync_autohide(hwnd);
            }
            LRESULT(0)
        }
        WM_DOCK_UPDATE => {
            let cfg_ptr = lparam.0 as *mut GlassConfig;
            if !cfg_ptr.is_null() {
                let new_cfg = *Box::from_raw(cfg_ptr);
                let layout_changed = new_cfg.corner_radius != st.config.corner_radius
                    || new_cfg.dock_icon_size != st.config.dock_icon_size
                    || new_cfg.dock_position != st.config.dock_position
                    || new_cfg.enable_menubar != st.config.enable_menubar;
                st.config = new_cfg;
                if layout_changed {
                    st.reposition_window(hwnd);
                } else {
                    st.present_frame(hwnd);
                }
                st.sync_autohide(hwnd);
            }
            LRESULT(0)
        }
        WM_DOCK_STOP => {
            if let Some(tip) = &st.tooltip {
                tip.hide();
            }
            if !st.backdrop_hwnd.is_invalid() {
                let _ = ShowWindow(st.backdrop_hwnd, SW_HIDE);
            }
            let _ = KillTimer(hwnd, TIMER_APPS);
            let _ = KillTimer(hwnd, TIMER_ANIM);
            let _ = KillTimer(hwnd, TIMER_AUTOHIDE);
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if !st.tracking_mouse {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                st.tracking_mouse = true;
            }
            let mx = (lparam.0 & 0xFFFF) as i16 as f32;
            let my = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let new_hover = find_hovered_slot(st, mx, my);
            st.mouse_axis = if new_hover.is_some() {
                Some(if st.is_vertical() { my } else { mx })
            } else {
                None
            };

            if new_hover != st.hovered_idx {
                st.hovered_idx = new_hover;
                if let Some(idx) = new_hover {
                    let (ax, ay) = st.slot_screen_center(idx);
                    if let (Some(item), Some(tip)) = (st.items.get(idx), &st.tooltip) {
                        tip.show_anchored(&item.label, ax, ay, st.pill_screen, st.config);
                    }
                } else if let Some(tip) = &st.tooltip {
                    tip.hide();
                }
            }

            if !st.animating {
                st.animating = true;
                let _ = SetTimer(hwnd, TIMER_ANIM, 16, None);
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            st.tracking_mouse = false;
            st.mouse_axis = None;
            st.hovered_idx = None;
            if let Some(tip) = &st.tooltip {
                tip.hide();
            }
            if !st.animating {
                st.animating = true;
                let _ = SetTimer(hwnd, TIMER_ANIM, 16, None);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let mx = (lparam.0 & 0xFFFF) as i16 as f32;
            let my = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            if let Some(idx) = find_hovered_slot(st, mx, my) {
                let (tx, ty) = st.slot_screen_center(idx);
                let cfg = st.config;
                if let Some(item) = st.items.get(idx).cloned() {
                    if !item.is_running {
                        if let Some(slot_b) = st.bounces.get_mut(idx) {
                            *slot_b = Some(Instant::now());
                            if !st.animating {
                                st.animating = true;
                                let _ = SetTimer(hwnd, TIMER_ANIM, 16, None);
                            }
                        }
                    }
                    if item.kind == DockItemKind::GlassForgeStudio {
                        let studio = FindWindowW(
                            None,
                            w!("GlassForge — Windows 11 to macOS Tahoe 26 Liquid Glass"),
                        )
                        .ok()
                        .filter(|h| !h.is_invalid() && IsWindow(*h).as_bool());
                        if let Some(sh) = studio {
                            if IsIconic(sh).as_bool() && (cfg.dock_hook_mask & 0b0010) != 0 {
                                st.peek_for_animation(hwnd);
                                animate_restore_window(sh, tx, ty, cfg);
                            } else {
                                dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0);
                            }
                        } else {
                            dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0);
                        }
                    } else {
                        st.peek_for_animation(hwnd);
                        activate_or_launch_animated(&item, tx, ty, cfg);
                    }
                }
            }
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let idx = find_hovered_slot(st, x as f32, y as f32);
            show_dock_context_menu(hwnd, st, idx, x, y);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
