use std::sync::OnceLock;

use glassforge_common::dwm::apply_overlay_acrylic;
use glassforge_common::graphics::{convert_bgra_to_clear_glass, GlassCanvas};
use glassforge_common::taskbar::get_primary_monitor_info;
use glassforge_common::{
    GlassConfig, HOST_ACTION_OPEN_STUDIO, HOST_ACTION_QUIT_APP, HOST_ACTION_RESTORE_SHELL,
    HOST_ACTION_TOGGLE_CLEAR_ICONS,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ELLIPSE, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, ClientToScreen, CreateRoundRectRgn, EndPaint, InvalidateRect, SetWindowRgn,
    PAINTSTRUCT,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DestroyWindow, GetClientRect, GetWindowLongPtrW, KillTimer, LoadCursorW, PostQuitMessage,
    RegisterClassW, SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    TrackPopupMenu, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, MF_CHECKED,
    MF_SEPARATOR, MF_STRING, SWP_NOACTIVATE, SW_HIDE, SW_SHOWNOACTIVATE, TPM_BOTTOMALIGN,
    TPM_LEFTALIGN, TPM_RETURNCMD, WM_APP, WM_DESTROY, WM_LBUTTONDOWN, WM_MOUSEMOVE,
    WM_PAINT, WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_POPUP,
};

use crate::apps::{activate_or_launch, build_dock_items, close_item_window, DockItem, DockItemKind, IconCache};
use crate::dispatch_host_action;

pub const WM_DOCK_UPDATE: u32 = WM_APP + 20;
pub const WM_DOCK_STOP: u32 = WM_APP + 21;
const WM_DOCK_INIT: u32 = WM_APP + 22;

const DOCK_CLASS: PCWSTR = w!("GlassForgeDockWnd");
const TIP_CLASS: PCWSTR = w!("GlassForgeDockTipWnd");
const TIMER_APPS: usize = 201;
const TIMER_ANIM: usize = 202;

static DOCK_CLASS_REG: OnceLock<()> = OnceLock::new();
static TIP_CLASS_REG: OnceLock<()> = OnceLock::new();

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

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
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                TIP_CLASS,
                w!("Dock Tooltip"),
                WS_POPUP,
                0,
                0,
                100,
                28,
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
            apply_overlay_acrylic(hwnd, &config, 0.85, true);
            Some(Self { hwnd, state_ptr })
        }
    }

    fn show_at(&self, label: &str, center_screen_x: i32, dock_top_y: i32, config: GlassConfig) {
        unsafe {
            if self.state_ptr.is_null() {
                return;
            }
            let st = &mut *self.state_ptr;
            st.text = label.to_string();
            st.config = config;
            let dpi = st.dpi_scale;
            let w = ((label.len() as f32 * 7.6 + 24.0) * dpi)
                .round()
                .clamp(s(66.0, dpi), s(190.0, dpi)) as i32;
            let h = s(28.0, dpi) as i32;
            let x = center_screen_x - w / 2;
            let y = dock_top_y - h - s(8.0, dpi) as i32;

            let r = s(10.0, dpi) as i32;
            let rgn = CreateRoundRectRgn(0, 0, w + 1, h + 1, r * 2, r * 2);
            let _ = SetWindowRgn(self.hwnd, rgn, true);
            apply_overlay_acrylic(self.hwnd, &config, 0.85, true);
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE);
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            let _ = InvalidateRect(self.hwnd, None, false);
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
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TooltipState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;
    if msg == WM_PAINT {
        let mut ps = PAINTSTRUCT::default();
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);
        let w = (rc.right - rc.left).max(1);
        let h = (rc.bottom - rc.top).max(1);
        if let Some(canvas) = st.canvas.as_mut() {
            if canvas.begin_draw(w, h) {
                let pal = st.config.palette();
                canvas.draw_liquid_glass_panel(
                    D2D_RECT_F {
                        left: 0.0,
                        top: 0.0,
                        right: w as f32,
                        bottom: h as f32,
                    },
                    s(10.0, st.dpi_scale),
                    &st.config,
                    1.2,
                );
                let (r, g, b) = if pal.is_dark {
                    (0.94, 0.96, 0.97)
                } else {
                    (0.10, 0.11, 0.12)
                };
                if let (Ok(brush), Ok(fmt)) = (
                    canvas.solid_brush(r, g, b, 0.96),
                    canvas.text_format(
                        w!("Segoe UI Variable Text"),
                        s(11.5, st.dpi_scale),
                        DWRITE_FONT_WEIGHT_SEMI_BOLD,
                        DWRITE_TEXT_ALIGNMENT_CENTER,
                        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    ),
                ) {
                    canvas.draw_text(
                        &st.text,
                        &fmt,
                        D2D_RECT_F {
                            left: 0.0,
                            top: 0.0,
                            right: w as f32,
                            bottom: h as f32,
                        },
                        &brush,
                    );
                }
                canvas.end_draw_to_hdc(hdc);
            }
        }
        let _ = EndPaint(hwnd, &ps);
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

struct DockState {
    config: GlassConfig,
    dpi_scale: f32,
    items: Vec<DockItem>,
    icon_cache: IconCache,
    scales: Vec<f32>,
    mouse_x: Option<f32>,
    hovered_idx: Option<usize>,
    tracking_mouse: bool,
    animating: bool,
    canvas: Option<GlassCanvas>,
    tooltip: Option<DockTooltip>,
    dock_w: i32,
    dock_h: i32,
    dock_y: i32,
}

impl DockState {
    fn divider_index(&self) -> usize {
        self.items
            .iter()
            .position(|it| it.kind == DockItemKind::GlassForgeStudio)
            .unwrap_or(self.items.len())
    }

    fn compute_dimensions(&self) -> (i32, i32) {
        let dpi = self.dpi_scale;
        let pad_x = s(14.0, dpi);
        let slot = s(52.0, dpi);
        let gap = s(6.0, dpi);
        let div_extra = s(18.0, dpi);
        let n = self.items.len().max(1) as f32;
        let w = (pad_x * 2.0 + n * slot + (n - 1.0).max(0.0) * gap + div_extra).round() as i32;
        let mon = get_primary_monitor_info();
        let clamped_w = w.min((mon.width - 36).max(320));
        let h = s(68.0, dpi) as i32;
        (clamped_w, h)
    }

    fn slot_centers(&self, width: f32) -> (Vec<f32>, f32) {
        let dpi = self.dpi_scale;
        let n = self.items.len();
        if n == 0 {
            return (Vec::new(), width * 0.5);
        }
        let div_idx = self.divider_index();
        let pad_x = s(14.0, dpi);
        let div_gap = s(18.0, dpi);
        let avail = (width - pad_x * 2.0 - div_gap).max(40.0);
        let step = avail / (n as f32);

        let mut centers = Vec::with_capacity(n);
        let mut x = pad_x + step * 0.5;
        let mut divider_x = width - pad_x;
        for i in 0..n {
            if i == div_idx {
                divider_x = x - step * 0.5 + div_gap * 0.5;
                x += div_gap;
            }
            centers.push(x);
            x += step;
        }
        (centers, divider_x)
    }

    fn reposition_window(&mut self, hwnd: HWND) {
        let (w, h) = self.compute_dimensions();
        let mon = get_primary_monitor_info();
        let dpi = self.dpi_scale;
        let margin_bottom = s(10.0, dpi) as i32;
        let x = mon.full_rect.left + (mon.width - w) / 2;
        let y = mon.full_rect.bottom - h - margin_bottom;
        self.dock_w = w;
        self.dock_h = h;
        self.dock_y = y;

        let pill_r = s((self.config.corner_radius as f32 + 4.0).clamp(14.0, 26.0), dpi) as i32;
        unsafe {
            let rgn = CreateRoundRectRgn(0, 0, w + 1, h + 1, pill_r * 2, pill_r * 2);
            let _ = SetWindowRgn(hwnd, rgn, true);
            let _ = SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE);
            apply_overlay_acrylic(hwnd, &self.config, 0.44, true);
        }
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
            self.reposition_window(hwnd);
            unsafe {
                let _ = InvalidateRect(hwnd, None, false);
            }
        }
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

        let mon = get_primary_monitor_info();
        let dpi = mon.dpi_scale.clamp(1.0, 2.5);

        let Ok(hwnd) = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            DOCK_CLASS,
            w!("GlassForge Tahoe Dock"),
            WS_POPUP,
            0,
            0,
            480,
            s(68.0, dpi) as i32,
            None,
            None,
            hinst,
            None,
        ) else {
            let _ = hwnd_tx.send(0);
            CoUninitialize();
            return;
        };

        let tooltip = DockTooltip::new(initial_config, dpi);
        let boxed = Box::new(DockState {
            config: initial_config,
            dpi_scale: dpi,
            items: Vec::new(),
            icon_cache: IconCache::default(),
            scales: Vec::new(),
            mouse_x: None,
            hovered_idx: None,
            tracking_mouse: false,
            animating: false,
            canvas: GlassCanvas::new().ok(),
            tooltip,
            dock_w: 480,
            dock_h: s(68.0, dpi) as i32,
            dock_y: mon.full_rect.bottom - s(78.0, dpi) as i32,
        });

        let raw_ptr = Box::into_raw(boxed);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw_ptr as isize);

        // Unblock caller immediately (< 1ms), then populate apps + position + show asynchronously on this thread
        let _ = hwnd_tx.send(hwnd.0 as isize);
        let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
            hwnd,
            WM_DOCK_INIT,
            WPARAM(0),
            LPARAM(0),
        );

        let mut msg = windows::Win32::UI::WindowsAndMessaging::MSG::default();
        while windows::Win32::UI::WindowsAndMessaging::GetMessageW(&mut msg, HWND::default(), 0, 0)
            .as_bool()
        {
            let _ = windows::Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
            windows::Win32::UI::WindowsAndMessaging::DispatchMessageW(&msg);
        }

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
    let Ok(brush) = canvas.solid_brush(fg_r, fg_g, fg_b, 0.94) else {
        return;
    };
    let half = sz * 0.28;
    unsafe {
        match glyph {
            1 => {
                // Finder folder glyph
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
                // Browser compass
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
                    D2D_POINT_2F {
                        x: cx - half * 0.45,
                        y: cy + half * 0.45,
                    },
                    D2D_POINT_2F {
                        x: cx + half * 0.45,
                        y: cy - half * 0.45,
                    },
                    &brush,
                    1.8 * dpi,
                    None,
                );
            }
            3 => {
                // Terminal prompt >_
                canvas.rt.DrawLine(
                    D2D_POINT_2F {
                        x: cx - half * 0.75,
                        y: cy - half * 0.45,
                    },
                    D2D_POINT_2F {
                        x: cx - half * 0.15,
                        y: cy,
                    },
                    &brush,
                    1.9 * dpi,
                    None,
                );
                canvas.rt.DrawLine(
                    D2D_POINT_2F {
                        x: cx - half * 0.75,
                        y: cy + half * 0.45,
                    },
                    D2D_POINT_2F {
                        x: cx - half * 0.15,
                        y: cy,
                    },
                    &brush,
                    1.9 * dpi,
                    None,
                );
                canvas.rt.DrawLine(
                    D2D_POINT_2F {
                        x: cx + half * 0.05,
                        y: cy + half * 0.42,
                    },
                    D2D_POINT_2F {
                        x: cx + half * 0.75,
                        y: cy + half * 0.42,
                    },
                    &brush,
                    1.9 * dpi,
                    None,
                );
            }
            6 => {
                // GlassForge Stacked Diamond Layers Emblem (matching Studio header icon)
                let stroke = 1.75 * dpi;
                let w = half * 0.96;
                let h_top = half * 0.42;
                let top_y = cy - half * 0.44;
                // Top diamond outline
                let p_n = D2D_POINT_2F { x: cx, y: top_y - h_top };
                let p_e = D2D_POINT_2F { x: cx + w, y: top_y };
                let p_s = D2D_POINT_2F { x: cx, y: top_y + h_top };
                let p_w = D2D_POINT_2F { x: cx - w, y: top_y };
                canvas.rt.DrawLine(p_n, p_e, &brush, stroke, None);
                canvas.rt.DrawLine(p_e, p_s, &brush, stroke, None);
                canvas.rt.DrawLine(p_s, p_w, &brush, stroke, None);
                canvas.rt.DrawLine(p_w, p_n, &brush, stroke, None);
                // Middle & bottom layered chevrons
                for dy in [half * 0.34, half * 0.70] {
                    let l = D2D_POINT_2F { x: cx - w, y: top_y + dy };
                    let m = D2D_POINT_2F { x: cx, y: top_y + dy + h_top };
                    let r = D2D_POINT_2F { x: cx + w, y: top_y + dy };
                    canvas.rt.DrawLine(l, m, &brush, stroke, None);
                    canvas.rt.DrawLine(m, r, &brush, stroke, None);
                }
            }
            7 => {
                // Trash bin
                canvas.rt.DrawLine(
                    D2D_POINT_2F {
                        x: cx - half * 0.85,
                        y: cy - half * 0.55,
                    },
                    D2D_POINT_2F {
                        x: cx + half * 0.85,
                        y: cy - half * 0.55,
                    },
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
                // Generic app square / settings gear ring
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

fn paint_dock(hwnd: HWND, st: &mut DockState) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi_scale;

    let (centers, divider_x) = st.slot_centers(wf);
    let div_idx = st.divider_index();

    if let Some(canvas) = st.canvas.as_mut() {
        if canvas.begin_draw(w, h) {
            let pal = st.config.palette();
            let pill_r = s((st.config.corner_radius as f32 + 4.0).clamp(14.0, 26.0), dpi);

            // 1. Floating Tahoe Liquid Glass Dock Capsule
            canvas.draw_liquid_glass_panel(
                D2D_RECT_F {
                    left: 0.0,
                    top: 0.0,
                    right: wf,
                    bottom: hf,
                },
                pill_r,
                &st.config,
                0.56,
            );

            // 2. Vertical Glass Divider before GlassForge + Trash
            if div_idx < st.items.len() {
                let div_alpha = if pal.is_dark { 0.24 } else { 0.36 };
                if let Ok(div_brush) = canvas.solid_brush(1.0, 1.0, 1.0, div_alpha) {
                    unsafe {
                        canvas.rt.DrawLine(
                            D2D_POINT_2F {
                                x: divider_x,
                                y: s(14.0, dpi),
                            },
                            D2D_POINT_2F {
                                x: divider_x,
                                y: hf - s(14.0, dpi),
                            },
                            &div_brush,
                            1.2 * dpi,
                            None,
                        );
                    }
                }
            }

            let clear_mode = st.config.clear_glass_icons != 0;
            let base_icon_sz = s(42.0, dpi);
            let center_y_base = hf * 0.5 - s(2.0, dpi);

            // 3. Draw every Tahoe Glass squircle app tile
            for (idx, item) in st.items.iter().enumerate() {
                let cx = centers[idx];
                let scale = st.scales.get(idx).copied().unwrap_or(1.0);
                let sz = base_icon_sz * scale;
                let lift = (scale - 1.0) * s(18.0, dpi);
                let cy = center_y_base - lift;
                let half = sz * 0.5;
                let tile_rect = D2D_RECT_F {
                    left: cx - half,
                    top: cy - half,
                    right: cx + half,
                    bottom: cy + half,
                };
                let tile_r = (sz * 0.24).clamp(s(8.0, dpi), s(14.0, dpi));
                let tile_rr = D2D1_ROUNDED_RECT {
                    rect: tile_rect,
                    radiusX: tile_r,
                    radiusY: tile_r,
                };

                let is_studio = item.kind == DockItemKind::GlassForgeStudio;
                let is_hovered = st.hovered_idx == Some(idx);

                // Tile background fill
                let tile_brush = if is_studio {
                    canvas.solid_brush(0.0, 0.40, 0.17, if is_hovered { 0.96 } else { 0.86 })
                } else if clear_mode {
                    if pal.is_dark {
                        canvas.solid_brush(1.0, 1.0, 1.0, if is_hovered { 0.26 } else { 0.15 })
                    } else {
                        canvas.solid_brush(1.0, 1.0, 1.0, if is_hovered { 0.62 } else { 0.44 })
                    }
                } else if pal.is_dark {
                    canvas.solid_brush(0.08, 0.34, 0.19, if is_hovered { 0.82 } else { 0.64 })
                } else {
                    canvas.solid_brush(0.0, 0.40, 0.17, if is_hovered { 0.84 } else { 0.72 })
                };

                if let Ok(tb) = tile_brush {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(&tile_rr, &tb);
                    }
                }

                // Liquid Glass top specular bevel inside every squircle icon tile
                let sheen_stops = [
                    D2D1_GRADIENT_STOP {
                        position: 0.0,
                        color: D2D1_COLOR_F {
                            r: 1.0,
                            g: 1.0,
                            b: 1.0,
                            a: if is_studio { 0.30 } else { 0.46 },
                        },
                    },
                    D2D1_GRADIENT_STOP {
                        position: 0.48,
                        color: D2D1_COLOR_F {
                            r: 1.0,
                            g: 1.0,
                            b: 1.0,
                            a: 0.0,
                        },
                    },
                ];
                if let Ok(grad) = canvas.vertical_gradient(tile_rect.top, tile_rect.bottom, &sheen_stops) {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(&tile_rr, &grad);
                    }
                }

                // Squircle rim border
                let rim_a = if is_hovered {
                    0.78
                } else if pal.is_dark {
                    0.28
                } else {
                    0.54
                };
                if let Ok(rim_brush) = canvas.solid_brush(1.0, 1.0, 1.0, rim_a) {
                    unsafe {
                        canvas.rt.DrawRoundedRectangle(&tile_rr, &rim_brush, 1.05, None);
                    }
                }

                // Icon bitmap OR vector fallback glyph
                let mut drew_bitmap = false;
                if !is_studio {
                    if let Some(raw_bgra) = &item.icon_bgra {
                        let processed = if clear_mode {
                            convert_bgra_to_clear_glass(raw_bgra, pal.is_dark)
                        } else {
                            raw_bgra.clone()
                        };
                        if let Some(bmp) = canvas.create_bitmap_from_bgra(
                            item.icon_size,
                            item.icon_size,
                            &processed,
                        ) {
                            let pad = sz * 0.19;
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
                    let (gr, gg, gb) = if is_studio || !clear_mode {
                        (1.0, 1.0, 1.0)
                    } else if pal.is_dark {
                        (0.92, 0.95, 0.94)
                    } else {
                        (0.10, 0.11, 0.12)
                    };
                    draw_fallback_glyph(canvas, item.fallback_glyph, cx, cy, sz, gr, gg, gb, dpi);
                }

                // Active running indicator dot beneath running apps
                if item.is_running {
                    let dot_brush = if is_studio {
                        canvas.solid_brush(0.47, 0.86, 0.55, 0.95)
                    } else if pal.is_dark {
                        canvas.solid_brush(0.95, 0.97, 0.98, 0.85)
                    } else {
                        canvas.solid_brush(0.0, 0.40, 0.17, 0.85)
                    };
                    if let Ok(db) = dot_brush {
                        unsafe {
                            canvas.rt.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: D2D_POINT_2F {
                                        x: cx,
                                        y: hf - s(5.5, dpi),
                                    },
                                    radiusX: s(2.2, dpi),
                                    radiusY: s(2.2, dpi),
                                },
                                &db,
                            );
                        }
                    }
                }
            }

            canvas.end_draw_to_hdc(hdc);
        }
    }

    unsafe {
        let _ = EndPaint(hwnd, &ps);
    }
}

fn step_magnification_animation(hwnd: HWND, st: &mut DockState) {
    let wf = st.dock_w as f32;
    let (centers, _) = st.slot_centers(wf);
    let influence_radius = s(105.0, st.dpi_scale);
    let mut still_moving = false;

    for (i, center_x) in centers.iter().enumerate() {
        let target = if let Some(mx) = st.mouse_x {
            let dist = (mx - *center_x).abs();
            if dist < influence_radius {
                let t = (dist / influence_radius) * std::f32::consts::FRAC_PI_2;
                1.0 + 0.22 * t.cos().powi(2)
            } else {
                1.0
            }
        } else {
            1.0
        };

        let cur = st.scales.get(i).copied().unwrap_or(1.0);
        let next = cur + (target - cur) * 0.30;
        if (next - target).abs() > 0.004 {
            still_moving = true;
            st.scales[i] = next;
        } else {
            st.scales[i] = target;
        }
    }

    unsafe {
        let _ = InvalidateRect(hwnd, None, false);
    }

    if !still_moving && st.mouse_x.is_none() && st.animating {
        st.animating = false;
        unsafe {
            let _ = KillTimer(hwnd, TIMER_ANIM);
        }
    }
}

fn show_dock_context_menu(hwnd: HWND, st: &DockState, idx: Option<usize>, client_x: i32, client_y: i32) {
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
        let icon_flags = if st.config.clear_glass_icons != 0 {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let _ = AppendMenuW(menu, icon_flags, 10, w!("Clear Glass App Icons"));
        let _ = AppendMenuW(menu, MF_STRING, 11, w!("Open GlassForge Studio"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_STRING, 20, w!("Restore Windows 11 Taskbar"));
        let _ = AppendMenuW(menu, MF_STRING, 21, w!("Quit GlassForge"));

        let mut pt = POINT {
            x: client_x,
            y: client_y,
        };
        let _ = ClientToScreen(hwnd, &mut pt);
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
        let _ = DestroyMenu(menu);

        match cmd {
            1 => {
                if let Some(item) = idx.and_then(|i| st.items.get(i)) {
                    if item.kind == DockItemKind::GlassForgeStudio {
                        dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0);
                    } else {
                        activate_or_launch(item);
                    }
                }
            }
            2 => {
                if let Some(item) = idx.and_then(|i| st.items.get(i)) {
                    close_item_window(item);
                }
            }
            10 => dispatch_host_action(HOST_ACTION_TOGGLE_CLEAR_ICONS, 0),
            11 => dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0),
            20 => dispatch_host_action(HOST_ACTION_RESTORE_SHELL, 0),
            21 => dispatch_host_action(HOST_ACTION_QUIT_APP, 0),
            _ => {}
        }
    }
}

fn find_hovered_slot(st: &DockState, mx: f32) -> Option<usize> {
    let (centers, _) = st.slot_centers(st.dock_w as f32);
    let half_hit = s(27.0, st.dpi_scale);
    centers
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| (mx - **a).abs().total_cmp(&(mx - **b).abs()))
        .and_then(|(i, cx)| if (mx - *cx).abs() <= half_hit { Some(i) } else { None })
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
            st.scales = vec![1.0f32; st.items.len()];
            st.reposition_window(hwnd);
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let _ = SetTimer(hwnd, TIMER_APPS, 950, None);
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_PAINT => {
            paint_dock(hwnd, st);
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_APPS {
                st.refresh_items(hwnd);
            } else if wparam.0 == TIMER_ANIM {
                step_magnification_animation(hwnd, st);
            }
            LRESULT(0)
        }
        WM_DOCK_UPDATE => {
            let cfg_ptr = lparam.0 as *mut GlassConfig;
            if !cfg_ptr.is_null() {
                let new_cfg = *Box::from_raw(cfg_ptr);
                let radius_changed = new_cfg.corner_radius != st.config.corner_radius;
                st.config = new_cfg;
                if radius_changed {
                    st.reposition_window(hwnd);
                } else {
                    apply_overlay_acrylic(hwnd, &st.config, 0.44, true);
                }
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_DOCK_STOP => {
            if let Some(tip) = &st.tooltip {
                tip.hide();
            }
            let _ = KillTimer(hwnd, TIMER_APPS);
            let _ = KillTimer(hwnd, TIMER_ANIM);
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
            st.mouse_x = Some(mx);

            let new_hover = find_hovered_slot(st, mx);
            if new_hover != st.hovered_idx {
                st.hovered_idx = new_hover;
                if let Some(idx) = new_hover {
                    let (centers, _) = st.slot_centers(st.dock_w as f32);
                    if let (Some(item), Some(cx), Some(tip)) =
                        (st.items.get(idx), centers.get(idx), &st.tooltip)
                    {
                        let mut pt = POINT {
                            x: *cx as i32,
                            y: 0,
                        };
                        let _ = ClientToScreen(hwnd, &mut pt);
                        tip.show_at(&item.label, pt.x, st.dock_y, st.config);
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
            st.mouse_x = None;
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
            if let Some(idx) = find_hovered_slot(st, mx) {
                if let Some(item) = st.items.get(idx) {
                    if item.kind == DockItemKind::GlassForgeStudio {
                        dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0);
                    } else {
                        activate_or_launch(item);
                    }
                }
            }
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let idx = find_hovered_slot(st, x as f32);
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
