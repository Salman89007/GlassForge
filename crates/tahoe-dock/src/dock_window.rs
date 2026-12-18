use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::OnceLock;

use glassforge_common::dwm::apply_overlay_acrylic;
use glassforge_common::graphics::{convert_bgra_to_clear_glass, GlassCanvas};
use glassforge_common::taskbar::{
    compute_tahoe_menubar_height, get_primary_monitor_info, get_window_class_name,
    has_popup_or_overlay_styles, is_excluded_window_class, is_normal_app_window,
    is_popup_menu_active,
};
use glassforge_common::{
    GlassConfig, DOCK_POS_LEFT, DOCK_POS_RIGHT, HOST_ACTION_OPEN_STUDIO, HOST_ACTION_QUIT_APP,
    HOST_ACTION_RESTORE_SHELL, HOST_ACTION_TOGGLE_CLEAR_ICONS,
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
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    FindWindowW, GetClientRect, GetCursorPos, GetForegroundWindow, GetWindow, GetWindowLongPtrW,
    GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, KillTimer, LoadCursorW,
    PostMessageW, PostQuitMessage, RegisterClassW, SetForegroundWindow, SetTimer,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, TrackPopupMenu, CS_HREDRAW, CS_VREDRAW,
    EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZESTART, GWL_EXSTYLE, GWL_STYLE, GWLP_USERDATA,
    GW_OWNER, HWND_TOPMOST, IDC_ARROW, MF_CHECKED, MF_SEPARATOR, MF_STRING, OBJID_WINDOW,
    SWP_NOACTIVATE, SW_HIDE, SW_SHOWNOACTIVATE, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD,
    WINEVENT_OUTOFCONTEXT, WM_APP, WM_DESTROY, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_NULL, WM_PAINT,
    WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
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
const TIP_CLASS: PCWSTR = w!("GlassForgeDockTipWnd");
const TIMER_APPS: usize = 201;
const TIMER_ANIM: usize = 202;
const TIMER_AUTOHIDE: usize = 203;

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

    fn show_anchored(
        &self,
        label: &str,
        anchor_x: i32,
        anchor_y: i32,
        dock_x: i32,
        dock_y: i32,
        dock_w: i32,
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
            let w = ((label.len() as f32 * 7.6 + 24.0) * dpi)
                .round()
                .clamp(s(66.0, dpi), s(190.0, dpi)) as i32;
            let h = s(28.0, dpi) as i32;
            let gap = s(8.0, dpi) as i32;

            let (x, y) = match config.dock_position {
                DOCK_POS_LEFT => (dock_x + dock_w + gap, anchor_y - h / 2),
                DOCK_POS_RIGHT => (dock_x - w - gap, anchor_y - h / 2),
                _ => (anchor_x - w / 2, dock_y - h - gap),
            };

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
                let is_dark = st.config.effective_is_dark();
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
                // Exact GlassForge Design System text colors (#E1E3E4 dark / #191C1D light)
                let (r, g, b) = if is_dark {
                    (0.882, 0.890, 0.894)
                } else {
                    (0.098, 0.110, 0.114)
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
    mouse_axis: Option<f32>,
    hovered_idx: Option<usize>,
    tracking_mouse: bool,
    animating: bool,
    autohide_target_visible: bool,
    autohide_progress: f32,
    startup_peek_ticks: u32,
    canvas: Option<GlassCanvas>,
    tooltip: Option<DockTooltip>,
    dock_x: i32,
    dock_y: i32,
    dock_w: i32,
    dock_h: i32,
}

impl DockState {
    fn is_vertical(&self) -> bool {
        self.config.dock_position == DOCK_POS_LEFT || self.config.dock_position == DOCK_POS_RIGHT
    }

    fn base_icon_px(&self) -> f32 {
        s(self.config.dock_icon_size.clamp(32, 52) as f32, self.dpi_scale)
    }

    fn divider_index(&self) -> usize {
        self.items
            .iter()
            .position(|it| it.kind == DockItemKind::GlassForgeStudio)
            .unwrap_or(self.items.len())
    }

    fn compute_dimensions(&self) -> (i32, i32) {
        let dpi = self.dpi_scale;
        let icon_base = self.config.dock_icon_size.clamp(32, 52) as f32;
        let pad = s(13.0, dpi);
        let slot = s(icon_base + 11.0, dpi);
        let gap = s(5.0, dpi);
        let div_extra = s(16.0, dpi);
        let n = self.items.len().max(1) as f32;
        let length = (pad * 2.0 + n * slot + (n - 1.0).max(0.0) * gap + div_extra).round() as i32;
        let thickness = s(icon_base + 26.0, dpi) as i32;
        let mon = get_primary_monitor_info();

        if self.is_vertical() {
            let max_h = (mon.height - s(92.0, dpi) as i32).max(260);
            (thickness, length.min(max_h))
        } else {
            let max_w = (mon.width - 36).max(320);
            (length.min(max_w), thickness)
        }
    }

    fn slot_centers(&self, major_len: f32) -> (Vec<f32>, f32) {
        let dpi = self.dpi_scale;
        let n = self.items.len();
        if n == 0 {
            return (Vec::new(), major_len * 0.5);
        }
        let div_idx = self.divider_index();
        let pad = s(13.0, dpi);
        let div_gap = s(16.0, dpi);
        let avail = (major_len - pad * 2.0 - div_gap).max(40.0);
        let step = avail / (n as f32);

        let mut centers = Vec::with_capacity(n);
        let mut pos = pad + step * 0.5;
        let mut divider_pos = major_len - pad;
        for i in 0..n {
            if i == div_idx {
                divider_pos = pos - step * 0.5 + div_gap * 0.5;
                pos += div_gap;
            }
            centers.push(pos);
            pos += step;
        }
        (centers, divider_pos)
    }

    fn slot_screen_center(&self, idx: usize) -> (i32, i32) {
        let major = if self.is_vertical() {
            self.dock_h as f32
        } else {
            self.dock_w as f32
        };
        let (centers, _) = self.slot_centers(major);
        let pos = centers
            .get(idx)
            .copied()
            .unwrap_or(major * 0.5)
            .round() as i32;
        if self.is_vertical() {
            (self.dock_x + self.dock_w / 2, self.dock_y + pos)
        } else {
            (self.dock_x + pos, self.dock_y + self.dock_h / 2)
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
            (self.dock_x + self.dock_w / 2, self.dock_y + self.dock_h / 2)
        }
    }

    fn peek_for_animation(&mut self, hwnd: HWND) {
        if self.config.dock_autohide != 0 {
            let dur_ticks = ((self.config.minimize_duration_ms.clamp(240, 800) + 420) / 32).max(18);
            self.startup_peek_ticks = self.startup_peek_ticks.max(dur_ticks);
            self.autohide_target_visible = true;
            self.autohide_progress = 1.0;
            self.apply_slide_position(hwnd);
        }
    }

    fn reposition_window(&mut self, hwnd: HWND) {
        let (w, h) = self.compute_dimensions();
        let mon = get_primary_monitor_info();
        let dpi = self.dpi_scale;
        let edge_margin = s(10.0, dpi) as i32;
        let top_bar_offset = if self.config.enable_menubar != 0 {
            compute_tahoe_menubar_height(dpi)
        } else {
            0
        };

        let (x, y) = match self.config.dock_position {
            DOCK_POS_LEFT => (
                mon.full_rect.left + edge_margin,
                mon.full_rect.top + top_bar_offset + (mon.height - top_bar_offset - h) / 2,
            ),
            DOCK_POS_RIGHT => (
                mon.full_rect.right - w - edge_margin,
                mon.full_rect.top + top_bar_offset + (mon.height - top_bar_offset - h) / 2,
            ),
            _ => (
                mon.full_rect.left + (mon.width - w) / 2,
                mon.full_rect.bottom - h - edge_margin,
            ),
        };

        self.dock_x = x;
        self.dock_y = y;
        self.dock_w = w;
        self.dock_h = h;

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
        // Keep active window bounds fresh for global Magic Lamp minimize interception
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
                self.apply_slide_position(hwnd);
            }
            unsafe {
                if !IsWindowVisible(hwnd).as_bool() {
                    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                }
            }
            return;
        }

        let mut pt = POINT::default();
        let has_cursor = unsafe { GetCursorPos(&mut pt).is_ok() };
        let mon = get_primary_monitor_info();
        let dpi = self.dpi_scale;
        let trigger = s(10.0, dpi) as i32;
        let keep_band = s(26.0, dpi) as i32;

        let near_edge = has_cursor
            && match self.config.dock_position {
                DOCK_POS_LEFT => pt.x <= mon.full_rect.left + trigger,
                DOCK_POS_RIGHT => pt.x >= mon.full_rect.right - trigger,
                _ => pt.y >= mon.full_rect.bottom - trigger,
            };
        let inside_dock = has_cursor
            && pt.x >= self.dock_x - keep_band
            && pt.x <= self.dock_x + self.dock_w + keep_band
            && pt.y >= self.dock_y - keep_band
            && pt.y <= self.dock_y + self.dock_h + keep_band;

        if self.startup_peek_ticks > 0 {
            self.startup_peek_ticks -= 1;
            self.autohide_target_visible = true;
        } else if near_edge {
            // Do not auto-reveal a hidden dock on top of an active desktop right-click menu
            if self.autohide_progress > 0.05 || !is_popup_menu_active() {
                self.autohide_target_visible = true;
            }
        } else if !inside_dock {
            self.autohide_target_visible = false;
        }

        let target = if self.autohide_target_visible { 1.0 } else { 0.0 };
        if (self.autohide_progress - target).abs() > 0.01 {
            self.autohide_progress += (target - self.autohide_progress) * 0.34;
            if (self.autohide_progress - target).abs() <= 0.02 {
                self.autohide_progress = target;
            }
            self.apply_slide_position(hwnd);
        } else if self.autohide_progress <= 0.01 {
            if let Some(tip) = &self.tooltip {
                tip.hide();
            }
        }
    }

    fn apply_slide_position(&self, hwnd: HWND) {
        let p = self.autohide_progress.clamp(0.0, 1.0);
        let hidden_frac = 1.0 - p;
        let edge_pad = s(14.0, self.dpi_scale);
        let (x, y) = match self.config.dock_position {
            DOCK_POS_LEFT => (
                self.dock_x - ((self.dock_w as f32 + edge_pad) * hidden_frac).round() as i32,
                self.dock_y,
            ),
            DOCK_POS_RIGHT => (
                self.dock_x + ((self.dock_w as f32 + edge_pad) * hidden_frac).round() as i32,
                self.dock_y,
            ),
            _ => (
                self.dock_x,
                self.dock_y + ((self.dock_h as f32 + edge_pad) * hidden_frac).round() as i32,
            ),
        };
        unsafe {
            if p <= 0.02 {
                let _ = ShowWindow(hwnd, SW_HIDE);
            } else {
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    x,
                    y,
                    self.dock_w,
                    self.dock_h,
                    SWP_NOACTIVATE,
                );
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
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
            // Allow GlassForge Studio's main window to enjoy the real Magic Lamp minimize,
            // while excluding any own-process popup/overlay windows.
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
            mouse_axis: None,
            hovered_idx: None,
            tracking_mouse: false,
            animating: false,
            autohide_target_visible: true,
            autohide_progress: 1.0,
            startup_peek_ticks: 90,
            canvas: GlassCanvas::new().ok(),
            tooltip,
            dock_x: 0,
            dock_y: mon.full_rect.bottom - s(78.0, dpi) as i32,
            dock_w: 480,
            dock_h: s(68.0, dpi) as i32,
        });

        let raw_ptr = Box::into_raw(boxed);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw_ptr as isize);
        ACTIVE_DOCK_HWND.store(hwnd.0 as isize, Ordering::SeqCst);

        // Install global WinEventHook on the Dock UI thread for real Magic Lamp minimize
        // interception whenever ANY Windows 11 app (or GlassForge Studio) minimizes!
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
    let Ok(brush) = canvas.solid_brush(fg_r, fg_g, fg_b, 0.94) else {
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
    let vertical = st.is_vertical();
    let major = if vertical { hf } else { wf };
    let (centers, divider_pos) = st.slot_centers(major);
    let div_idx = st.divider_index();
    let base_icon_sz = st.base_icon_px();

    if let Some(canvas) = st.canvas.as_mut() {
        if canvas.begin_draw(w, h) {
            let is_dark = st.config.effective_is_dark();
            let (acc_r, acc_g, acc_b) = st.config.accent_rgb_f(false);
            let (acc_hi_r, acc_hi_g, acc_hi_b) = st.config.accent_rgb_f(is_dark);
            let pill_r = s((st.config.corner_radius as f32 + 4.0).clamp(14.0, 26.0), dpi);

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

            // Divider separating apps from GlassForge + Trash
            if div_idx < st.items.len() {
                let div_alpha = if is_dark { 0.24 } else { 0.36 };
                if let Ok(div_brush) = canvas.solid_brush(1.0, 1.0, 1.0, div_alpha) {
                    unsafe {
                        if vertical {
                            canvas.rt.DrawLine(
                                D2D_POINT_2F { x: s(14.0, dpi), y: divider_pos },
                                D2D_POINT_2F { x: wf - s(14.0, dpi), y: divider_pos },
                                &div_brush,
                                1.2 * dpi,
                                None,
                            );
                        } else {
                            canvas.rt.DrawLine(
                                D2D_POINT_2F { x: divider_pos, y: s(14.0, dpi) },
                                D2D_POINT_2F { x: divider_pos, y: hf - s(14.0, dpi) },
                                &div_brush,
                                1.2 * dpi,
                                None,
                            );
                        }
                    }
                }
            }

            let clear_mode = st.config.clear_glass_icons != 0;

            for (idx, item) in st.items.iter().enumerate() {
                let pos = centers[idx];
                let scale = st.scales.get(idx).copied().unwrap_or(1.0);
                let sz = (base_icon_sz * scale).min((if vertical { wf } else { hf }) - s(10.0, dpi));
                let lift = (scale - 1.0) * s(14.0, dpi);

                let (cx, cy) = match st.config.dock_position {
                    DOCK_POS_LEFT => (wf * 0.5 + s(2.0, dpi) + lift * 0.4, pos),
                    DOCK_POS_RIGHT => (wf * 0.5 - s(2.0, dpi) - lift * 0.4, pos),
                    _ => (pos, hf * 0.5 - s(2.0, dpi) - lift),
                };

                let half = sz * 0.5;
                let tile_rect = D2D_RECT_F {
                    left: cx - half,
                    top: cy - half,
                    right: cx + half,
                    bottom: cy + half,
                };
                let tile_r = (sz * 0.24).clamp(s(7.0, dpi), s(14.0, dpi));
                let tile_rr = D2D1_ROUNDED_RECT {
                    rect: tile_rect,
                    radiusX: tile_r,
                    radiusY: tile_r,
                };

                let is_studio = item.kind == DockItemKind::GlassForgeStudio;
                let is_hovered = st.hovered_idx == Some(idx);

                let tile_brush = if is_studio {
                    canvas.solid_brush(acc_r, acc_g, acc_b, if is_hovered { 0.98 } else { 0.88 })
                } else if clear_mode {
                    if is_dark {
                        canvas.solid_brush(1.0, 1.0, 1.0, if is_hovered { 0.26 } else { 0.15 })
                    } else {
                        canvas.solid_brush(1.0, 1.0, 1.0, if is_hovered { 0.62 } else { 0.44 })
                    }
                } else {
                    canvas.solid_brush(acc_r, acc_g, acc_b, if is_hovered { 0.88 } else { 0.72 })
                };

                if let Ok(tb) = tile_brush {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(&tile_rr, &tb);
                    }
                }

                // Specular top bevel inside tile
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
                        color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 0.0 },
                    },
                ];
                if let Ok(grad) = canvas.vertical_gradient(tile_rect.top, tile_rect.bottom, &sheen_stops) {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(&tile_rr, &grad);
                    }
                }

                let rim_a = if is_hovered {
                    0.78
                } else if is_dark {
                    0.28
                } else {
                    0.54
                };
                if let Ok(rim_brush) = canvas.solid_brush(1.0, 1.0, 1.0, rim_a) {
                    unsafe {
                        canvas.rt.DrawRoundedRectangle(&tile_rr, &rim_brush, 1.05, None);
                    }
                }

                let mut drew_bitmap = false;
                if !is_studio {
                    if let Some(raw_bgra) = &item.icon_bgra {
                        let processed = if clear_mode {
                            convert_bgra_to_clear_glass(raw_bgra, is_dark)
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
                    } else if is_dark {
                        (0.92, 0.95, 0.94)
                    } else {
                        (0.10, 0.11, 0.12)
                    };
                    draw_fallback_glyph(canvas, item.fallback_glyph, cx, cy, sz, gr, gg, gb, dpi);
                }

                if item.is_running {
                    let dot_brush = canvas.solid_brush(acc_hi_r, acc_hi_g, acc_hi_b, 0.92);
                    if let Ok(db) = dot_brush {
                        let dot_pt = match st.config.dock_position {
                            DOCK_POS_LEFT => D2D_POINT_2F { x: s(5.5, dpi), y: pos },
                            DOCK_POS_RIGHT => D2D_POINT_2F { x: wf - s(5.5, dpi), y: pos },
                            _ => D2D_POINT_2F { x: pos, y: hf - s(5.5, dpi) },
                        };
                        unsafe {
                            canvas.rt.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: dot_pt,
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
    let major = if st.is_vertical() {
        st.dock_h as f32
    } else {
        st.dock_w as f32
    };
    let (centers, _) = st.slot_centers(major);
    let influence_radius = s(108.0, st.dpi_scale);
    let max_boost = if st.config.dock_magnification != 0 {
        ((st.config.dock_wave_scale_pct.clamp(110, 175) as f32 / 100.0) - 1.0).min(0.45)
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
        let icon_flags = if st.config.clear_glass_icons != 0 {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let _ = AppendMenuW(menu, icon_flags, 10, w!("Clear Glass App Icons"));
        let _ = AppendMenuW(menu, MF_STRING, 11, w!("Open GlassForge Workbench"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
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
            10 => dispatch_host_action(HOST_ACTION_TOGGLE_CLEAR_ICONS, 0),
            11 => dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0),
            20 => dispatch_host_action(HOST_ACTION_RESTORE_SHELL, 0),
            21 => dispatch_host_action(HOST_ACTION_QUIT_APP, 0),
            _ => {}
        }
    }
}

fn find_hovered_slot(st: &DockState, axis_pos: f32) -> Option<usize> {
    let major = if st.is_vertical() {
        st.dock_h as f32
    } else {
        st.dock_w as f32
    };
    let (centers, _) = st.slot_centers(major);
    let half_hit = st.base_icon_px() * 0.65;
    centers
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| (axis_pos - **a).abs().total_cmp(&(axis_pos - **b).abs()))
        .and_then(|(i, c)| if (axis_pos - *c).abs() <= half_hit { Some(i) } else { None })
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
            st.reposition_window(hwnd);
            st.autohide_target_visible = true;
            st.autohide_progress = 1.0;
            st.startup_peek_ticks = if st.config.dock_autohide != 0 { 90 } else { 0 };
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            let _ = SetTimer(hwnd, TIMER_APPS, 950, None);
            let _ = SetTimer(hwnd, TIMER_AUTOHIDE, 32, None);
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
                    apply_overlay_acrylic(hwnd, &st.config, 0.44, true);
                }
                st.sync_autohide(hwnd);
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
            let axis = if st.is_vertical() { my } else { mx };
            st.mouse_axis = Some(axis);

            let new_hover = find_hovered_slot(st, axis);
            if new_hover != st.hovered_idx {
                st.hovered_idx = new_hover;
                if let Some(idx) = new_hover {
                    let major = if st.is_vertical() {
                        st.dock_h as f32
                    } else {
                        st.dock_w as f32
                    };
                    let (centers, _) = st.slot_centers(major);
                    if let (Some(item), Some(cpos), Some(tip)) =
                        (st.items.get(idx), centers.get(idx), &st.tooltip)
                    {
                        let mut pt = if st.is_vertical() {
                            POINT {
                                x: 0,
                                y: *cpos as i32,
                            }
                        } else {
                            POINT {
                                x: *cpos as i32,
                                y: 0,
                            }
                        };
                        let _ = ClientToScreen(hwnd, &mut pt);
                        tip.show_anchored(
                            &item.label,
                            pt.x,
                            pt.y,
                            st.dock_x,
                            st.dock_y,
                            st.dock_w,
                            st.config,
                        );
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
            let axis = if st.is_vertical() { my } else { mx };
            if let Some(idx) = find_hovered_slot(st, axis) {
                let (tx, ty) = st.slot_screen_center(idx);
                let cfg = st.config;
                if let Some(item) = st.items.get(idx).cloned() {
                    if item.kind == DockItemKind::GlassForgeStudio {
                        let studio = FindWindowW(
                            None,
                            w!("GlassForge — Windows 11 to macOS Tahoe Liquid Glass"),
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
            let axis = if st.is_vertical() { y as f32 } else { x as f32 };
            let idx = find_hovered_slot(st, axis);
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
