use std::mem::size_of;
use std::sync::OnceLock;

use glassforge_common::graphics::GlassCanvas;
use glassforge_common::icons::{
    draw_apple_logo, draw_battery_capsule, draw_bluetooth_rune, draw_control_center_icon,
    draw_magnifying_glass, draw_mute_slash, draw_siri_orb, draw_speaker_icon, draw_wifi_signal,
};
use glassforge_common::system::open_shell_target;
use glassforge_common::taskbar::{
    compute_tahoe_menubar_height, compute_tahoe_work_area, fit_all_open_windows_to_work_area,
    get_primary_monitor_info, get_work_area,
};
use glassforge_common::{
    GlassConfig, CC_STYLE_MACOS, CC_STYLE_TAHOE_MODULAR, HOST_ACTION_OPEN_STUDIO,
    ICON_STYLE_CLEAR, ICON_STYLE_DARK, ICON_STYLE_DEFAULT, ICON_STYLE_TINTED, PRESET_CLEAR,
    PRESET_MIDNIGHT, PRESET_TINTED, TRAY_BIT_BLUETOOTH, TRAY_BIT_GLASSFORGE, TRAY_BIT_ONEDRIVE,
    TRAY_BIT_SECURITY, TRAY_BIT_VOLUME, TRAY_BIT_WIFI,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{D2D1_ELLIPSE, D2D1_ROUNDED_RECT};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::Shell::{
    SHAppBarMessage, ABE_TOP, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, ABN_POSCHANGED,
    APPBARDATA,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, GetWindowRect, KillTimer,
    LoadCursorW, PostQuitMessage, RegisterClassW, SetTimer, SetWindowLongPtrW, SetWindowPos,
    CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE, WM_APP,
    WM_DESTROY, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};

use crate::about_mac::AboutMacWindow;
use crate::control_center::ControlCenterWindow;
use crate::dispatch_host_action;
use crate::glass_menu::{GlassMenuItem, GlassMenuPopup, PopupKind};
use crate::notification_center::NotificationCenterWindow;
use crate::spotlight::SpotlightWindow;
use crate::system_info::{query_system_snapshot, SystemSnapshot};

pub const WM_MENUBAR_UPDATE: u32 = WM_APP + 10;
pub const WM_MENUBAR_STOP: u32 = WM_APP + 11;
const WM_APPBAR_CALLBACK: u32 = WM_APP + 12;
pub const WM_MENUBAR_SPOTLIGHT: u32 = WM_APP + 13;
pub const WM_MENUBAR_ABOUT_MAC: u32 = WM_APP + 14;
pub const WM_MENUBAR_NOTIFICATIONS: u32 = WM_APP + 15;

const MENUBAR_CLASS: PCWSTR = w!("GlassForgeMenuBarWnd");
const TIMER_REFRESH: usize = 101;
const TIMER_HOVER_ANIM: usize = 102;
static CLASS_REG: OnceLock<()> = OnceLock::new();

pub struct MenuBarState {
    pub config: GlassConfig,
    snapshot: SystemSnapshot,
    dpi_scale: f32,
    screen_x: i32,
    screen_y: i32,
    screen_w: i32,
    bar_h: i32,
    appbar_registered: bool,
    canvas: Option<GlassCanvas>,
    control_center: Option<ControlCenterWindow>,
    notification_center: Option<NotificationCenterWindow>,
    about_mac: Option<AboutMacWindow>,
    glass_menu: Option<GlassMenuPopup>,
    spotlight: Option<SpotlightWindow>,
    hover_item: i32,
    hover_alpha: f32,
    hover_animating: bool,
    overflow_expanded: bool,
}

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

unsafe fn register_or_position_top_appbar(hwnd: HWND, st: &mut MenuBarState) {
    let mon = get_primary_monitor_info();
    let dpi = mon.dpi_scale.clamp(1.0, 2.5);
    let bar_h = compute_tahoe_menubar_height(dpi);
    st.dpi_scale = dpi;
    st.screen_x = mon.full_rect.left;
    st.screen_y = mon.full_rect.top;
    st.screen_w = mon.width;
    st.bar_h = bar_h;

    if !st.appbar_registered {
        let mut abd_new = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: hwnd,
            uCallbackMessage: WM_APPBAR_CALLBACK,
            ..Default::default()
        };
        if SHAppBarMessage(ABM_NEW, &mut abd_new) != 0 {
            st.appbar_registered = true;
        }
    }

    let mut target_rc = RECT {
        left: mon.full_rect.left,
        top: mon.full_rect.top,
        right: mon.full_rect.right,
        bottom: mon.full_rect.top + bar_h,
    };

    if st.appbar_registered {
        let mut abd = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: hwnd,
            uEdge: ABE_TOP,
            rc: target_rc,
            ..Default::default()
        };
        let _ = SHAppBarMessage(ABM_QUERYPOS, &mut abd);
        abd.rc.top = mon.full_rect.top;
        abd.rc.bottom = abd.rc.top + bar_h;
        abd.rc.left = mon.full_rect.left;
        abd.rc.right = mon.full_rect.right;
        let _ = SHAppBarMessage(ABM_SETPOS, &mut abd);
        target_rc = abd.rc;
    }

    st.screen_x = target_rc.left;
    st.screen_y = target_rc.top;
    st.screen_w = (target_rc.right - target_rc.left).max(320);
    st.bar_h = (target_rc.bottom - target_rc.top).max(bar_h);

    let _ = SetWindowPos(
        hwnd,
        HWND_TOPMOST,
        st.screen_x,
        st.screen_y,
        st.screen_w,
        st.bar_h,
        SWP_NOACTIVATE,
    );
}

unsafe fn unregister_top_appbar(hwnd: HWND, st: &mut MenuBarState) {
    if st.appbar_registered {
        let mut abd = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: hwnd,
            ..Default::default()
        };
        let _ = SHAppBarMessage(ABM_REMOVE, &mut abd);
        st.appbar_registered = false;
    }
}

pub fn run_menubar_loop(
    initial_config: GlassConfig,
    hwnd_tx: std::sync::mpsc::Sender<isize>,
) {
    unsafe {
        let Ok(hmod) = GetModuleHandleW(None) else {
            let _ = hwnd_tx.send(0);
            return;
        };
        let hinst: HINSTANCE = hmod.into();

        CLASS_REG.get_or_init(|| {
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(menubar_wnd_proc),
                hInstance: hinst,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: MENUBAR_CLASS,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);
        });

        let mon = get_primary_monitor_info();
        let dpi = mon.dpi_scale.clamp(1.0, 2.5);
        let bar_h = compute_tahoe_menubar_height(dpi);

        let Ok(hwnd) = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            MENUBAR_CLASS,
            w!("GlassForge Menu Bar"),
            WS_POPUP | WS_VISIBLE,
            mon.full_rect.left,
            mon.full_rect.top,
            mon.width,
            bar_h,
            None,
            None,
            hinst,
            None,
        ) else {
            let _ = hwnd_tx.send(0);
            return;
        };

        let snapshot = query_system_snapshot(
            &SystemSnapshot::default(),
            initial_config.display_brightness,
        );
        let cc = ControlCenterWindow::new(initial_config, snapshot.clone(), dpi);
        let nc = NotificationCenterWindow::new(initial_config, snapshot.clone(), dpi);
        let about = AboutMacWindow::new(initial_config, dpi);
        let glass_menu = GlassMenuPopup::new(initial_config, dpi);
        let spotlight = SpotlightWindow::new(initial_config, dpi);

        let boxed = Box::new(MenuBarState {
            config: initial_config,
            snapshot,
            dpi_scale: dpi,
            screen_x: mon.full_rect.left,
            screen_y: mon.full_rect.top,
            screen_w: mon.width,
            bar_h,
            appbar_registered: false,
            canvas: GlassCanvas::new().ok(),
            control_center: cc,
            notification_center: nc,
            about_mac: about,
            glass_menu,
            spotlight,
            hover_item: -1,
            hover_alpha: 0.0,
            hover_animating: false,
            overflow_expanded: false,
        });
        let raw_ptr = Box::into_raw(boxed);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw_ptr as isize);

        register_or_position_top_appbar(hwnd, &mut *raw_ptr);
        fit_all_open_windows_to_work_area(compute_tahoe_work_area(true));
        render_menubar(hwnd, &mut *raw_ptr);
        let _ = SetTimer(hwnd, TIMER_REFRESH, 600, None);
        let _ = hwnd_tx.send(hwnd.0 as isize);

        let mut msg = windows::Win32::UI::WindowsAndMessaging::MSG::default();
        while windows::Win32::UI::WindowsAndMessaging::GetMessageW(&mut msg, HWND::default(), 0, 0)
            .as_bool()
        {
            let _ = windows::Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
            windows::Win32::UI::WindowsAndMessaging::DispatchMessageW(&msg);
        }

        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        drop(Box::from_raw(raw_ptr));
    }
}

#[derive(Clone, Copy)]
struct TraySlot {
    bit: u32,
    id: i32,
    rect: D2D_RECT_F,
}

struct BarLayout {
    logo: D2D_RECT_F,
    app_name: D2D_RECT_F,
    menus: [D2D_RECT_F; 6],
    overflow_btn: Option<D2D_RECT_F>,
    tray_slots: Vec<TraySlot>,
    battery: D2D_RECT_F,
    spotlight: Option<D2D_RECT_F>,
    control_center: D2D_RECT_F,
    siri: Option<D2D_RECT_F>,
    clock: D2D_RECT_F,
}

fn compute_layout(st: &MenuBarState, w: f32, h: f32) -> BarLayout {
    let dpi = st.dpi_scale;
    let pad_y = s(2.5, dpi);
    let top = pad_y;
    let bot = h - pad_y;

    let mut x = s(8.0, dpi);
    let logo = D2D_RECT_F {
        left: x,
        top,
        right: x + s(28.0, dpi),
        bottom: bot,
    };
    x = logo.right + s(2.0, dpi);

    let app_w = ((st.snapshot.active_app.len() as f32 * 6.9 + 14.0) * dpi)
        .clamp(s(52.0, dpi), s(156.0, dpi));
    let app_name = D2D_RECT_F {
        left: x,
        top,
        right: x + app_w,
        bottom: bot,
    };
    x = app_name.right + s(2.0, dpi);

    let labels = ["File", "Edit", "View", "Go", "Window", "Help"];
    let mut menus = [D2D_RECT_F::default(); 6];
    for (i, lbl) in labels.iter().enumerate() {
        let mw = (lbl.len() as f32 * 6.9 + 17.0) * dpi;
        menus[i] = D2D_RECT_F {
            left: x,
            top,
            right: x + mw,
            bottom: bot,
        };
        x = menus[i].right + s(1.0, dpi);
    }

    // Authentic right side order matching video (`04:50`, `01:04`):
    // [Overflow] [Tray: GlassForge, OneDrive, Security, Volume, Bluetooth] [Battery 100%+Capsule] [Wi-Fi] [Spotlight] [Control Center] [Siri] [Sat Feb 15  12:45 PM]
    let tray_gap = s((st.config.tray_icon_spacing as f32).clamp(4.0, 16.0) * 0.44, dpi);
    let mut rx = w - s(8.0, dpi);

    let clock_w = ((st.snapshot.clock_text.len() as f32 * 6.7 + 16.0) * dpi)
        .clamp(s(126.0, dpi), s(178.0, dpi));
    let clock = D2D_RECT_F {
        left: rx - clock_w,
        top,
        right: rx,
        bottom: bot,
    };
    rx = clock.left - s(3.0, dpi);

    let siri = if st.config.show_siri_icon != 0 {
        let sw = s(24.0, dpi);
        let r = D2D_RECT_F {
            left: rx - sw,
            top,
            right: rx,
            bottom: bot,
        };
        rx = r.left - tray_gap;
        Some(r)
    } else {
        None
    };

    let cc_w = s(26.0, dpi);
    let control_center = D2D_RECT_F {
        left: rx - cc_w,
        top,
        right: rx,
        bottom: bot,
    };
    rx = control_center.left - tray_gap;

    let spotlight = if st.config.enable_spotlight != 0 {
        let sw = s(25.0, dpi);
        let r = D2D_RECT_F {
            left: rx - sw,
            top,
            right: rx,
            bottom: bot,
        };
        rx = r.left - tray_gap;
        Some(r)
    } else {
        None
    };

    // Wi-Fi placed right beside Spotlight just like frame `04:50`!
    let all_bits = [
        (TRAY_BIT_WIFI, 21),
        (TRAY_BIT_VOLUME, 22),
        (TRAY_BIT_BLUETOOTH, 25),
        (TRAY_BIT_SECURITY, 23),
        (TRAY_BIT_ONEDRIVE, 24),
        (TRAY_BIT_GLASSFORGE, 20),
    ];

    let mask = if (st.config.menubar_hook_mask & 0b0001) == 0 {
        0
    } else {
        st.config.tray_mask
    };
    let has_hidden = (mask & 0b11_1111) != 0b11_1111;
    let slot_w = s(24.0, dpi);
    let mut tray_slots = Vec::with_capacity(6);

    // Place Wi-Fi immediately left of Spotlight, then Battery capsule, then remaining tray items!
    let wifi_show = (mask & TRAY_BIT_WIFI) != 0 || (st.overflow_expanded && st.config.tray_auto_collapse != 0);
    if wifi_show {
        let r = D2D_RECT_F {
            left: rx - slot_w,
            top,
            right: rx,
            bottom: bot,
        };
        tray_slots.push(TraySlot { bit: TRAY_BIT_WIFI, id: 21, rect: r });
        rx = r.left - tray_gap;
    }

    // Authentic macOS Battery percentage + rounded capsule (`100% [====]`)
    let bat_w = s(62.0, dpi);
    let battery = D2D_RECT_F {
        left: rx - bat_w,
        top,
        right: rx,
        bottom: bot,
    };
    rx = battery.left - tray_gap;

    for (bit, id) in all_bits.into_iter().skip(1) {
        let show = (mask & bit) != 0 || (st.overflow_expanded && st.config.tray_auto_collapse != 0);
        if show {
            let r = D2D_RECT_F {
                left: rx - slot_w,
                top,
                right: rx,
                bottom: bot,
            };
            tray_slots.push(TraySlot { bit, id, rect: r });
            rx = r.left - tray_gap;
        }
    }

    let overflow_btn = if st.config.tray_auto_collapse != 0 && has_hidden {
        let ow = s(19.0, dpi);
        let r = D2D_RECT_F {
            left: rx - ow,
            top,
            right: rx,
            bottom: bot,
        };
        Some(r)
    } else {
        None
    };

    BarLayout {
        logo,
        app_name,
        menus,
        overflow_btn,
        tray_slots,
        battery,
        spotlight,
        control_center,
        siri,
        clock,
    }
}

fn hit(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn build_apple_menu_items(cfg: &GlassConfig) -> Vec<GlassMenuItem> {
    vec![
        GlassMenuItem::new(4, "About This Mac", "", false, true, false),
        GlassMenuItem::new(20, "System Settings…", "", false, false, false),
        GlassMenuItem::new(32, "App Store…", "", false, true, false),
        GlassMenuItem::new(5, "Launchpad", "Ctrl+Alt+L", false, false, false),
        GlassMenuItem::new(3, "Spotlight Search…", "Ctrl+Alt+Space", false, true, false),
        GlassMenuItem::new(21, "Force Quit…", "⌥⌘⎋", false, true, false),
        GlassMenuItem::new(34, "Sleep", "", false, false, false),
        GlassMenuItem::new(33, "Lock Screen", "⌃⌘Q", false, true, false),
        GlassMenuItem::new(1, "GlassForge Studio…", "Ctrl+Alt+G", false, false, false),
        GlassMenuItem::new(10, "Glass: Clear", "", cfg.preset == PRESET_CLEAR, false, false),
        GlassMenuItem::new(11, "Glass: Tinted Mist", "", cfg.preset == PRESET_TINTED, false, false),
        GlassMenuItem::new(12, "Glass: Midnight", "", cfg.preset == PRESET_MIDNIGHT, true, false),
        GlassMenuItem::new(30, "Restore Windows 11 Shell", "Ctrl+Alt+Shift+R", false, false, false),
        GlassMenuItem::new(31, "Quit GlassForge", "", false, false, true),
    ]
}

fn build_active_app_menu_items(app_name: &str) -> Vec<GlassMenuItem> {
    vec![
        GlassMenuItem::new(4, format!("About {}", app_name), "", false, true, false),
        GlassMenuItem::new(20, "Settings…", "⌘,", false, true, false),
        GlassMenuItem::new(35, format!("Hide {}", app_name), "⌘H", false, false, false),
        GlassMenuItem::new(6, "Mission Control", "Ctrl+Alt+↑", false, true, false),
        GlassMenuItem::new(36, format!("Quit {}", app_name), "⌘Q", false, false, true),
    ]
}

fn build_dropdown_items(idx: usize, cfg: &GlassConfig) -> Vec<GlassMenuItem> {
    match idx {
        // File
        0 => vec![
            GlassMenuItem::new(25, "New Finder Window", "⌘N", false, false, false),
            GlassMenuItem::new(26, "New Terminal Window", "", false, true, false),
            GlassMenuItem::new(1, "Open GlassForge Workbench", "Ctrl+Alt+G", false, false, false),
        ],
        // Edit
        1 => vec![
            GlassMenuItem::new(24, "Clipboard History…", "", false, false, false),
            GlassMenuItem::new(23, "Personalization…", "", false, false, false),
        ],
        // View
        2 => vec![
            GlassMenuItem::new(18, "Tahoe Clear Menu Bar", "", cfg.menubar_transparent != 0, true, false),
            GlassMenuItem::new(19, "Control Center: macOS Classic", "", cfg.control_center_style == CC_STYLE_MACOS, false, false),
            GlassMenuItem::new(39, "Control Center: Tahoe Modular", "", cfg.control_center_style == CC_STYLE_TAHOE_MODULAR, true, false),
            GlassMenuItem::new(14, "Icons: Default Color", "", cfg.icon_style == ICON_STYLE_DEFAULT, false, false),
            GlassMenuItem::new(15, "Icons: Dark", "", cfg.icon_style == ICON_STYLE_DARK, false, false),
            GlassMenuItem::new(16, "Icons: Clear Glass", "", cfg.icon_style == ICON_STYLE_CLEAR, false, false),
            GlassMenuItem::new(17, "Icons: Tinted", "", cfg.icon_style == ICON_STYLE_TINTED, true, false),
            GlassMenuItem::new(2, "System Tray Manager…", "", false, false, false),
        ],
        // Go
        3 => vec![
            GlassMenuItem::new(28, "Desktop", "⇧⌘D", false, false, false),
            GlassMenuItem::new(29, "Documents", "⇧⌘O", false, false, false),
            GlassMenuItem::new(27, "Downloads", "⌥⌘L", false, true, false),
            GlassMenuItem::new(5, "Applications (Launchpad)", "Ctrl+Alt+L", false, false, false),
            GlassMenuItem::new(3, "Spotlight Search…", "Ctrl+Alt+Space", false, false, false),
        ],
        // Window (authentic macOS Sequoia window tiling & multitasking!)
        4 => vec![
            GlassMenuItem::new(40, "Tile Window to Left of Screen", "Ctrl+Alt+←", false, false, false),
            GlassMenuItem::new(41, "Tile Window to Right of Screen", "Ctrl+Alt+→", false, false, false),
            GlassMenuItem::new(42, "Center Window", "", false, false, false),
            GlassMenuItem::new(43, "Fill Screen", "Ctrl+Alt+↵", false, true, false),
            GlassMenuItem::new(6, "Mission Control", "Ctrl+Alt+↑", false, false, false),
            GlassMenuItem::new(7, "Stage Manager", "", cfg.stage_manager_enabled != 0, false, false),
            GlassMenuItem::new(8, "App Switcher", "Ctrl+Alt+Tab", false, true, false),
            GlassMenuItem::new(1, "GlassForge Workbench", "Ctrl+Alt+G", false, false, false),
        ],
        // Help
        _ => vec![
            GlassMenuItem::new(3, "Search with Spotlight", "Ctrl+Alt+Space", false, true, false),
            GlassMenuItem::new(4, "About This Mac", "", false, false, false),
            GlassMenuItem::new(1, "GlassForge v3.0 Studio", "", false, false, false),
        ],
    }
}

fn draw_tray_glyph(
    canvas: &GlassCanvas,
    bit: u32,
    rect: D2D_RECT_F,
    dpi: f32,
    fg: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
    accent: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
    monochrome: bool,
    snapshot: &SystemSnapshot,
) {
    let cx = (rect.left + rect.right) * 0.5;
    let cy = (rect.top + rect.bottom) * 0.5;
    let stroke = 1.45 * dpi;
    let b = if monochrome { fg } else { accent };

    unsafe {
        match bit {
            TRAY_BIT_GLASSFORGE => {
                let w = s(5.2, dpi);
                let h = s(2.3, dpi);
                let ty = cy - s(2.2, dpi);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: ty - h }, D2D_POINT_2F { x: cx + w, y: ty }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + w, y: ty }, D2D_POINT_2F { x: cx, y: ty + h }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: ty + h }, D2D_POINT_2F { x: cx - w, y: ty }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - w, y: ty }, D2D_POINT_2F { x: cx, y: ty - h }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - w, y: ty + s(3.1, dpi) }, D2D_POINT_2F { x: cx, y: ty + s(3.1, dpi) + h }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: ty + s(3.1, dpi) + h }, D2D_POINT_2F { x: cx + w, y: ty + s(3.1, dpi) }, b, stroke, None);
            }
            TRAY_BIT_WIFI => {
                if let Ok(dim) = canvas.solid_brush(1.0, 1.0, 1.0, 0.30) {
                    let on = snapshot.wifi_radio_on;
                    let sig = if snapshot.wifi_connected { 100 } else { 0 };
                    draw_wifi_signal(canvas, cx, cy, s(15.5, dpi), sig, on, fg, &dim, 1.45 * dpi);
                }
            }
            TRAY_BIT_VOLUME => {
                draw_speaker_icon(
                    canvas,
                    cx,
                    cy,
                    s(15.0, dpi),
                    if snapshot.volume_muted { 0 } else { snapshot.volume_pct },
                    fg,
                    1.35 * dpi,
                );
                if snapshot.volume_muted {
                    draw_mute_slash(canvas, cx, cy, s(14.0, dpi), fg, 1.45 * dpi);
                }
            }
            TRAY_BIT_SECURITY => {
                let w = s(4.4, dpi);
                let h = s(5.3, dpi);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: cy - h }, D2D_POINT_2F { x: cx + w, y: cy - h * 0.55 }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + w, y: cy - h * 0.55 }, D2D_POINT_2F { x: cx + w * 0.8, y: cy + h * 0.35 }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + w * 0.8, y: cy + h * 0.35 }, D2D_POINT_2F { x: cx, y: cy + h }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: cy + h }, D2D_POINT_2F { x: cx - w * 0.8, y: cy + h * 0.35 }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - w * 0.8, y: cy + h * 0.35 }, D2D_POINT_2F { x: cx - w, y: cy - h * 0.55 }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - w, y: cy - h * 0.55 }, D2D_POINT_2F { x: cx, y: cy - h }, b, stroke, None);
            }
            TRAY_BIT_ONEDRIVE => {
                let r = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: cx - s(5.4, dpi),
                        top: cy - s(1.5, dpi),
                        right: cx + s(5.4, dpi),
                        bottom: cy + s(3.8, dpi),
                    },
                    radiusX: s(2.6, dpi),
                    radiusY: s(2.6, dpi),
                };
                canvas.rt.DrawRoundedRectangle(&r, fg, stroke, None);
                canvas.rt.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F { x: cx - s(1.0, dpi), y: cy - s(2.1, dpi) },
                        radiusX: s(3.0, dpi),
                        radiusY: s(2.4, dpi),
                    },
                    fg,
                    stroke,
                    None,
                );
            }
            _ => {
                if snapshot.bt_radio_on {
                    draw_bluetooth_rune(canvas, cx, cy, s(14.0, dpi), fg, 1.35 * dpi);
                    if snapshot.bt_connected_count > 0 {
                        // Authentic macOS active Bluetooth side-dots when a device is connected
                        let r = s(1.15, dpi);
                        canvas.rt.FillEllipse(
                            &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx - s(5.6, dpi), y: cy }, radiusX: r, radiusY: r },
                            fg,
                        );
                        canvas.rt.FillEllipse(
                            &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx + s(5.6, dpi), y: cy }, radiusX: r, radiusY: r },
                            fg,
                        );
                    }
                } else if let Ok(dim) = canvas.solid_brush(0.55, 0.58, 0.64, 0.55) {
                    draw_bluetooth_rune(canvas, cx, cy, s(14.0, dpi), &dim, 1.35 * dpi);
                }
            }
        }
    }
}

fn render_menubar(hwnd: HWND, st: &mut MenuBarState) {
    let w = st.screen_w.max(1);
    let h = st.bar_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi_scale;
    let layout = compute_layout(st, wf, hf);

    let Some(canvas) = st.canvas.as_mut() else {
        return;
    };
    if !canvas.begin_draw(w, h) {
        return;
    }

    let transparent_mode = st.config.menubar_transparent != 0 && st.config.reduce_transparency == 0;
    let is_dark = st.config.effective_is_dark();

    if transparent_mode {
        // Tahoe 26 completely transparent borderless Menu Bar mode
        let feather = [
            D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 0.02, g: 0.06, b: 0.14, a: 0.24 } },
            D2D1_GRADIENT_STOP { position: 0.65, color: D2D1_COLOR_F { r: 0.02, g: 0.06, b: 0.14, a: 0.08 } },
            D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.02, g: 0.06, b: 0.14, a: 0.01 } },
        ];
        if let Ok(grad) = canvas.vertical_gradient(0.0, hf, &feather) {
            unsafe {
                canvas.rt.FillRectangle(&D2D_RECT_F { left: 0.0, top: 0.0, right: wf, bottom: hf }, &grad);
            }
        }
    } else {
        // Authentic macOS Sequoia/Sonoma frosted translucent Menu Bar (`00:36`, `04:50`)
        let (pr, pg, pb) = st.config.effective_rgb();
        let alpha = if is_dark {
            ((st.config.effective_opacity_percent() as f32 / 100.0) * 0.85).clamp(0.54, 0.92)
        } else {
            ((st.config.effective_opacity_percent() as f32 / 100.0) * 0.78).clamp(0.46, 0.88)
        };
        let bar_stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: D2D1_COLOR_F {
                    r: pr as f32 / 255.0,
                    g: pg as f32 / 255.0,
                    b: pb as f32 / 255.0,
                    a: (alpha + 0.06).min(0.94),
                },
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: D2D1_COLOR_F {
                    r: pr as f32 / 255.0,
                    g: pg as f32 / 255.0,
                    b: pb as f32 / 255.0,
                    a: alpha,
                },
            },
        ];
        if let Ok(bg) = canvas.vertical_gradient(0.0, hf, &bar_stops) {
            unsafe {
                canvas.rt.FillRectangle(&D2D_RECT_F { left: 0.0, top: 0.0, right: wf, bottom: hf }, &bg);
            }
        }
        if let Ok(rim) = canvas.solid_brush(
            if is_dark { 1.0 } else { 0.0 },
            if is_dark { 1.0 } else { 0.0 },
            if is_dark { 1.0 } else { 0.0 },
            if is_dark { 0.14 } else { 0.08 },
        ) {
            unsafe {
                canvas.rt.DrawLine(
                    D2D_POINT_2F { x: 0.0, y: hf - 0.5 },
                    D2D_POINT_2F { x: wf, y: hf - 0.5 },
                    &rim,
                    1.0,
                    None,
                );
            }
        }
    }

    let dark_text = !transparent_mode && !is_dark;
    let shadow_a = if transparent_mode { 0.42 } else { 0.0 };
    let (fg_r, fg_g, fg_b) = if dark_text { (0.08, 0.09, 0.12) } else { (1.0, 1.0, 1.0) };
    let (acc_r, acc_g, acc_b) = st.config.accent_rgb_f(!dark_text);
    let open_slot = st.glass_menu.as_ref().map(|m| m.current_slot_id()).unwrap_or(-1);

    let hover_bg = if dark_text {
        (0.0, 0.0, 0.0, 0.10 * st.hover_alpha.clamp(0.0, 1.0))
    } else {
        (1.0, 1.0, 1.0, 0.22 * st.hover_alpha.clamp(0.0, 1.0))
    };
    let active_bg = if dark_text {
        (0.0, 0.0, 0.0, 0.14)
    } else {
        (1.0, 1.0, 1.0, 0.28)
    };

    if let (
        Ok(fg_brush),
        Ok(muted_brush),
        Ok(hover_brush),
        Ok(active_brush),
        Ok(accent_brush),
        Ok(bolt_brush),
        Ok(bold_fmt),
        Ok(reg_fmt),
        Ok(clock_fmt),
    ) = (
        canvas.solid_brush(fg_r, fg_g, fg_b, 0.96),
        canvas.solid_brush(fg_r, fg_g, fg_b, 0.90),
        canvas.solid_brush(hover_bg.0, hover_bg.1, hover_bg.2, hover_bg.3),
        canvas.solid_brush(active_bg.0, active_bg.1, active_bg.2, active_bg.3),
        canvas.solid_brush(acc_r, acc_g, acc_b, 0.96),
        canvas.solid_brush(
            if dark_text { 1.0 } else { 0.08 },
            if dark_text { 1.0 } else { 0.10 },
            if dark_text { 1.0 } else { 0.14 },
            0.96,
        ),
        canvas.text_format(w!("Segoe UI Variable Text"), s(12.5, dpi), DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(12.4, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(12.0, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
    ) {
        let draw_pill = |id: i32, rect: D2D_RECT_F| {
            let is_open = open_slot == id;
            let is_hov = st.hover_item == id && st.hover_alpha > 0.02;
            if is_open || is_hov {
                let rad = s(5.0, dpi);
                let rr = D2D1_ROUNDED_RECT { rect, radiusX: rad, radiusY: rad };
                unsafe {
                    canvas.rt.FillRoundedRectangle(&rr, if is_open { &active_brush } else { &hover_brush });
                }
            }
        };

        // 0: Authentic Vector macOS Apple Logo (`00:36`, `00:48`)
        draw_pill(0, layout.logo);
        let lcx = (layout.logo.left + layout.logo.right) * 0.5;
        let lcy = (layout.logo.top + layout.logo.bottom) * 0.5;
        draw_apple_logo(canvas, lcx, lcy, s(16.0, dpi), &fg_brush);

        // 1: Bold Active App Name
        draw_pill(1, layout.app_name);
        canvas.draw_text_shadowed(&st.snapshot.active_app, &bold_fmt, layout.app_name, &fg_brush, shadow_a, dpi);

        // 2..7: File Edit View Go Window Help
        let labels = ["File", "Edit", "View", "Go", "Window", "Help"];
        for (i, lbl) in labels.iter().enumerate() {
            draw_pill((2 + i) as i32, layout.menus[i]);
            canvas.draw_text_shadowed(lbl, &reg_fmt, layout.menus[i], &muted_brush, shadow_a, dpi);
        }

        // 19: Overflow chevron
        if let Some(ov) = layout.overflow_btn {
            draw_pill(19, ov);
            canvas.draw_text_shadowed(if st.overflow_expanded { "›" } else { "‹" }, &bold_fmt, ov, &muted_brush, shadow_a, dpi);
        }

        // Bridged Tray Icons (including crisp smooth 3-arc Wi-Fi, Volume, Bluetooth!)
        let mono = st.config.tray_monochrome != 0;
        for slot in &layout.tray_slots {
            draw_pill(slot.id, slot.rect);
            draw_tray_glyph(canvas, slot.bit, slot.rect, dpi, &fg_brush, &accent_brush, mono, &st.snapshot);
        }

        // 11: Authentic macOS Battery `100%` + Rounded Capsule Icon (`04:50`)
        draw_pill(11, layout.battery);
        let pct = st.snapshot.battery_percent.unwrap_or(100);
        let pct_str = format!("{}%", pct);
        if let Ok(bfmt) = canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(11.4, dpi),
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_TRAILING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ) {
            canvas.draw_text_shadowed(
                &pct_str,
                &bfmt,
                D2D_RECT_F {
                    left: layout.battery.left,
                    top: layout.battery.top,
                    right: layout.battery.right - s(28.0, dpi),
                    bottom: layout.battery.bottom,
                },
                &fg_brush,
                shadow_a,
                dpi,
            );
        }
        draw_battery_capsule(
            canvas,
            layout.battery.right - s(25.0, dpi),
            (layout.battery.top + layout.battery.bottom) * 0.5,
            pct,
            st.snapshot.battery_charging,
            &fg_brush,
            &fg_brush,
            &bolt_brush,
            dpi,
        );

        // 14: Spotlight Magnifying Glass (`04:50`)
        if let Some(sp) = layout.spotlight {
            draw_pill(14, sp);
            draw_magnifying_glass(
                canvas,
                (sp.left + sp.right) * 0.5,
                (sp.top + sp.bottom) * 0.5,
                s(14.5, dpi),
                &fg_brush,
                1.5 * dpi,
            );
        }

        // 12: Authentic macOS Control Center Dual-Toggle Icon (`04:50`)
        draw_pill(12, layout.control_center);
        draw_control_center_icon(
            canvas,
            (layout.control_center.left + layout.control_center.right) * 0.5,
            (layout.control_center.top + layout.control_center.bottom) * 0.5,
            dpi,
            &fg_brush,
        );

        // 15: Iridescent macOS Siri / Intelligence Orb (`04:50`)
        if let Some(siri_rc) = layout.siri {
            draw_pill(15, siri_rc);
            draw_siri_orb(
                canvas,
                (siri_rc.left + siri_rc.right) * 0.5,
                (siri_rc.top + siri_rc.bottom) * 0.5,
                s(6.8, dpi),
            );
        }

        // 13: Clickable Date & Time -> Notification Center & Widgets (`01:40`, `04:50`)
        draw_pill(13, layout.clock);
        canvas.draw_text_shadowed(
            &st.snapshot.clock_text,
            &clock_fmt,
            D2D_RECT_F {
                left: layout.clock.left,
                top: layout.clock.top,
                right: layout.clock.right - s(6.0, dpi),
                bottom: layout.clock.bottom,
            },
            &fg_brush,
            shadow_a,
            dpi,
        );
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y, 255);
}

fn hide_all_popups(st: &MenuBarState) {
    if let Some(cc) = &st.control_center {
        cc.hide();
    }
    if let Some(nc) = &st.notification_center {
        nc.hide();
    }
    if let Some(gm) = &st.glass_menu {
        gm.hide();
    }
    if let Some(sp) = &st.spotlight {
        sp.hide();
    }
}

fn open_menu_for_slot(st: &MenuBarState, layout: &BarLayout, slot_id: i32) {
    let Some(gm) = &st.glass_menu else { return };
    let anchor_y = st.screen_y + st.bar_h;
    match slot_id {
        0 => gm.show_menu(
            st.config,
            st.snapshot.clone(),
            0,
            build_apple_menu_items(&st.config),
            st.screen_x + layout.logo.left as i32,
            anchor_y,
            st.screen_w,
        ),
        1 => gm.show_menu(
            st.config,
            st.snapshot.clone(),
            1,
            build_active_app_menu_items(&st.snapshot.active_app),
            st.screen_x + layout.app_name.left as i32,
            anchor_y,
            st.screen_w,
        ),
        2..=7 => {
            let mi = (slot_id - 2) as usize;
            gm.show_menu(
                st.config,
                st.snapshot.clone(),
                slot_id,
                build_dropdown_items(mi, &st.config),
                st.screen_x + layout.menus[mi].left as i32,
                anchor_y,
                st.screen_w,
            );
        }
        _ => {}
    }
}

unsafe extern "system" fn menubar_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut MenuBarState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_REFRESH {
                let track_fg = (st.config.menubar_hook_mask & 0b1000) != 0;
                let mut next = query_system_snapshot(&st.snapshot, st.config.display_brightness);
                if !track_fg {
                    next.active_app = "Finder".to_string();
                }
                let changed = next.active_app != st.snapshot.active_app
                    || next.clock_text != st.snapshot.clock_text
                    || next.wifi_connected != st.snapshot.wifi_connected
                    || next.wifi_radio_on != st.snapshot.wifi_radio_on
                    || next.bt_radio_on != st.snapshot.bt_radio_on
                    || next.bt_connected_count != st.snapshot.bt_connected_count
                    || next.volume_pct != st.snapshot.volume_pct
                    || next.volume_muted != st.snapshot.volume_muted
                    || next.battery_percent != st.snapshot.battery_percent;
                st.snapshot = next;
                if let Some(cc) = &st.control_center {
                    cc.update(st.config, st.snapshot.clone());
                }
                if let Some(nc) = &st.notification_center {
                    nc.update(st.config, st.snapshot.clone());
                }
                if changed {
                    render_menubar(hwnd, st);
                }
            } else if wparam.0 == TIMER_HOVER_ANIM {
                let target = if st.hover_item >= 0 { 1.0 } else { 0.0 };
                st.hover_alpha += (target - st.hover_alpha) * 0.36;
                if (st.hover_alpha - target).abs() <= 0.02 {
                    st.hover_alpha = target;
                    st.hover_animating = false;
                    let _ = KillTimer(hwnd, TIMER_HOVER_ANIM);
                }
                render_menubar(hwnd, st);
            }
            LRESULT(0)
        }
        WM_MENUBAR_UPDATE => {
            let cfg_ptr = lparam.0 as *mut GlassConfig;
            if !cfg_ptr.is_null() {
                let new_cfg = *Box::from_raw(cfg_ptr);
                st.config = new_cfg;
                if let Some(cc) = &st.control_center {
                    cc.update(st.config, st.snapshot.clone());
                }
                if let Some(nc) = &st.notification_center {
                    nc.update(st.config, st.snapshot.clone());
                }
                if let Some(about) = &st.about_mac {
                    about.update_config(st.config);
                }
                if let Some(sp) = &st.spotlight {
                    sp.update_config(st.config);
                }
                render_menubar(hwnd, st);
            }
            LRESULT(0)
        }
        WM_MENUBAR_SPOTLIGHT => {
            let sp_vis = st.spotlight.as_ref().is_some_and(|s| s.is_visible());
            hide_all_popups(st);
            if !sp_vis {
                if let Some(sp) = &st.spotlight {
                    sp.toggle(st.config);
                }
            }
            LRESULT(0)
        }
        WM_MENUBAR_ABOUT_MAC => {
            hide_all_popups(st);
            if let Some(about) = &st.about_mac {
                about.show(st.config);
            }
            LRESULT(0)
        }
        WM_MENUBAR_NOTIFICATIONS => {
            if let Some(cc) = &st.control_center {
                cc.hide();
            }
            if let Some(gm) = &st.glass_menu {
                gm.hide();
            }
            if let Some(sp) = &st.spotlight {
                sp.hide();
            }
            if let Some(nc) = &st.notification_center {
                nc.toggle(st.config, st.snapshot.clone());
            }
            LRESULT(0)
        }
        WM_APPBAR_CALLBACK => {
            if wparam.0 as u32 == ABN_POSCHANGED {
                let mon = get_primary_monitor_info();
                let dpi = mon.dpi_scale.clamp(1.0, 2.5);
                let bar_h = compute_tahoe_menubar_height(dpi);
                let mut cur_rc = RECT::default();
                let _ = GetWindowRect(hwnd, &mut cur_rc);
                let work = get_work_area();
                let already_aligned = st.appbar_registered
                    && cur_rc.left == mon.full_rect.left
                    && cur_rc.top == mon.full_rect.top
                    && cur_rc.right == mon.full_rect.right
                    && cur_rc.bottom == mon.full_rect.top + bar_h
                    && (work.top - (mon.full_rect.top + bar_h)).abs() <= 1;
                if !already_aligned {
                    register_or_position_top_appbar(hwnd, st);
                    render_menubar(hwnd, st);
                }
            }
            LRESULT(0)
        }
        WM_MENUBAR_STOP => {
            hide_all_popups(st);
            if let Some(about) = &st.about_mac {
                about.hide();
            }
            unregister_top_appbar(hwnd, st);
            let _ = KillTimer(hwnd, TIMER_REFRESH);
            let _ = KillTimer(hwnd, TIMER_HOVER_ANIM);
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let mut tme = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            let _ = TrackMouseEvent(&mut tme);
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let layout = compute_layout(st, st.screen_w as f32, st.bar_h as f32);

            let mut idx = -1;
            if hit(&layout.logo, x, y) {
                idx = 0;
            } else if hit(&layout.app_name, x, y) {
                idx = 1;
            } else if let Some(mi) = layout.menus.iter().position(|r| hit(r, x, y)) {
                idx = (2 + mi) as i32;
            } else if layout.overflow_btn.as_ref().is_some_and(|r| hit(r, x, y)) {
                idx = 19;
            } else if let Some(slot) = layout.tray_slots.iter().find(|s| hit(&s.rect, x, y)) {
                idx = slot.id;
            } else if hit(&layout.battery, x, y) {
                idx = 11;
            } else if layout.spotlight.as_ref().is_some_and(|r| hit(r, x, y)) {
                idx = 14;
            } else if hit(&layout.control_center, x, y) {
                idx = 12;
            } else if layout.siri.as_ref().is_some_and(|r| hit(r, x, y)) {
                idx = 15;
            } else if hit(&layout.clock, x, y) {
                idx = 13;
            }

            if idx != st.hover_item {
                st.hover_item = idx;
                // Authentic macOS Menu Bar glide: if a left menu (0..=7) is already open, hovering another glides seamlessly!
                if let Some(gm) = &st.glass_menu {
                    let cur = gm.current_slot_id();
                    if (0..=7).contains(&cur) && (0..=7).contains(&idx) && cur != idx {
                        open_menu_for_slot(st, &layout, idx);
                    }
                }
                if !st.hover_animating {
                    st.hover_animating = true;
                    let _ = SetTimer(hwnd, TIMER_HOVER_ANIM, 16, None);
                }
                render_menubar(hwnd, st);
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            if st.hover_item != -1 {
                st.hover_item = -1;
                if !st.hover_animating {
                    st.hover_animating = true;
                    let _ = SetTimer(hwnd, TIMER_HOVER_ANIM, 16, None);
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let layout = compute_layout(st, st.screen_w as f32, st.bar_h as f32);
            let anchor_y = st.screen_y + st.bar_h;

            let open_slot = st.glass_menu.as_ref().map(|m| m.current_slot_id()).unwrap_or(-1);

            if hit(&layout.logo, x, y) {
                hide_all_popups(st);
                if open_slot != 0 {
                    open_menu_for_slot(st, &layout, 0);
                }
            } else if hit(&layout.app_name, x, y) {
                hide_all_popups(st);
                if open_slot != 1 {
                    open_menu_for_slot(st, &layout, 1);
                }
            } else if let Some(mi) = layout.menus.iter().position(|r| hit(r, x, y)) {
                let slot_id = (2 + mi) as i32;
                hide_all_popups(st);
                if open_slot != slot_id {
                    open_menu_for_slot(st, &layout, slot_id);
                }
            } else if layout.overflow_btn.as_ref().is_some_and(|r| hit(r, x, y)) {
                st.overflow_expanded = !st.overflow_expanded;
                render_menubar(hwnd, st);
            } else if let Some(slot) = layout.tray_slots.iter().find(|s| hit(&s.rect, x, y)) {
                match slot.bit {
                    TRAY_BIT_GLASSFORGE => dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0),
                    TRAY_BIT_WIFI => {
                        hide_all_popups(st);
                        if open_slot != 21 {
                            if let Some(gm) = &st.glass_menu {
                                gm.show_status_popover(
                                    PopupKind::WifiPopover,
                                    21,
                                    st.config,
                                    st.snapshot.clone(),
                                    st.screen_x + slot.rect.right as i32,
                                    anchor_y,
                                    st.screen_w,
                                );
                            }
                        }
                    }
                    TRAY_BIT_VOLUME => {
                        hide_all_popups(st);
                        if open_slot != 22 {
                            if let Some(gm) = &st.glass_menu {
                                gm.show_status_popover(
                                    PopupKind::VolumePopover,
                                    22,
                                    st.config,
                                    st.snapshot.clone(),
                                    st.screen_x + slot.rect.right as i32,
                                    anchor_y,
                                    st.screen_w,
                                );
                            }
                        }
                    }
                    TRAY_BIT_BLUETOOTH => {
                        hide_all_popups(st);
                        if open_slot != 25 {
                            if let Some(gm) = &st.glass_menu {
                                gm.show_status_popover(
                                    PopupKind::BluetoothPopover,
                                    25,
                                    st.config,
                                    st.snapshot.clone(),
                                    st.screen_x + slot.rect.right as i32,
                                    anchor_y,
                                    st.screen_w,
                                );
                            }
                        }
                    }
                    TRAY_BIT_SECURITY => open_shell_target("windowsdefender:"),
                    TRAY_BIT_ONEDRIVE => open_shell_target("ms-settings:sync"),
                    _ => {}
                }
            } else if hit(&layout.battery, x, y) {
                hide_all_popups(st);
                if open_slot != 11 {
                    if let Some(gm) = &st.glass_menu {
                        gm.show_status_popover(
                            PopupKind::BatteryPopover,
                            11,
                            st.config,
                            st.snapshot.clone(),
                            st.screen_x + layout.battery.right as i32,
                            anchor_y,
                            st.screen_w,
                        );
                    }
                }
            } else if layout.spotlight.as_ref().is_some_and(|r| hit(r, x, y))
                || layout.siri.as_ref().is_some_and(|r| hit(r, x, y))
            {
                let vis = st.spotlight.as_ref().is_some_and(|s| s.is_visible());
                hide_all_popups(st);
                if !vis {
                    if let Some(sp) = &st.spotlight {
                        sp.toggle(st.config);
                    }
                }
            } else if hit(&layout.control_center, x, y) {
                if let Some(gm) = &st.glass_menu {
                    gm.hide();
                }
                if let Some(nc) = &st.notification_center {
                    nc.hide();
                }
                if let Some(sp) = &st.spotlight {
                    sp.hide();
                }
                if let Some(cc) = &st.control_center {
                    cc.toggle(st.screen_x + st.screen_w, anchor_y);
                }
            } else if hit(&layout.clock, x, y) {
                if let Some(gm) = &st.glass_menu {
                    gm.hide();
                }
                if let Some(cc) = &st.control_center {
                    cc.hide();
                }
                if let Some(sp) = &st.spotlight {
                    sp.hide();
                }
                if let Some(nc) = &st.notification_center {
                    nc.toggle(st.config, st.snapshot.clone());
                }
            }
            render_menubar(hwnd, st);
            LRESULT(0)
        }
        WM_DESTROY => {
            unregister_top_appbar(hwnd, st);
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
