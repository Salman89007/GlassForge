use std::mem::size_of;
use std::sync::OnceLock;

use glassforge_common::graphics::GlassCanvas;
use glassforge_common::taskbar::{
    compute_tahoe_menubar_height, compute_tahoe_work_area, fit_all_open_windows_to_work_area,
    get_primary_monitor_info, get_work_area,
};
use glassforge_common::{
    GlassConfig, HOST_ACTION_OPEN_STUDIO, ICON_STYLE_CLEAR, ICON_STYLE_DARK, ICON_STYLE_DEFAULT,
    ICON_STYLE_TINTED, PRESET_CLEAR, PRESET_MIDNIGHT, PRESET_TINTED, TRAY_BIT_BLUETOOTH,
    TRAY_BIT_GLASSFORGE, TRAY_BIT_ONEDRIVE, TRAY_BIT_SECURITY, TRAY_BIT_VOLUME, TRAY_BIT_WIFI,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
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
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::Shell::{
    SHAppBarMessage, ShellExecuteW, ABE_TOP, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS,
    ABN_POSCHANGED, APPBARDATA,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, GetWindowRect, KillTimer,
    LoadCursorW, PostQuitMessage, RegisterClassW, SetTimer, SetWindowLongPtrW, SetWindowPos,
    CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE, SW_SHOW,
    WM_APP, WM_DESTROY, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};

use crate::control_center::ControlCenterWindow;
use crate::dispatch_host_action;
use crate::glass_menu::{GlassMenuItem, GlassMenuPopup};
use crate::spotlight::SpotlightWindow;
use crate::system_info::{query_system_snapshot, SystemSnapshot};

pub const WM_MENUBAR_UPDATE: u32 = WM_APP + 10;
pub const WM_MENUBAR_STOP: u32 = WM_APP + 11;
pub const WM_MENUBAR_SPOTLIGHT: u32 = WM_APP + 13;
const WM_APPBAR_CALLBACK: u32 = WM_APP + 12;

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

/// Registers `GlassForgeMenuBarWnd` as a real native Windows Top AppBar (`ABE_TOP`) so Windows
/// reserves the exact 28px (DPI-scaled) macOS Tahoe 26 top Menu Bar zone cleanly.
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

        // WS_EX_LAYERED gives true macOS Tahoe 26 completely transparent borderless rendering!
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

        let snapshot = query_system_snapshot("Finder");
        let cc = ControlCenterWindow::new(initial_config, snapshot.clone(), dpi);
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
        let _ = SetTimer(hwnd, TIMER_REFRESH, 500, None);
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
    spotlight: Option<D2D_RECT_F>,
    battery: Option<D2D_RECT_F>,
    control_center: D2D_RECT_F,
    clock: D2D_RECT_F,
}

fn compute_layout(st: &MenuBarState, w: f32, h: f32) -> BarLayout {
    let dpi = st.dpi_scale;
    let pad_y = s(3.0, dpi);
    let top = pad_y;
    let bot = h - pad_y;

    let mut x = s(10.0, dpi);
    let logo = D2D_RECT_F {
        left: x,
        top,
        right: x + s(28.0, dpi),
        bottom: bot,
    };
    x = logo.right + s(3.0, dpi);

    let app_w = ((st.snapshot.active_app.len() as f32 * 7.6 + 18.0) * dpi)
        .clamp(s(58.0, dpi), s(162.0, dpi));
    let app_name = D2D_RECT_F {
        left: x,
        top,
        right: x + app_w,
        bottom: bot,
    };
    x = app_name.right + s(3.0, dpi);

    // Authentic macOS Tahoe 26 menu sequence (`frame_01`: File Edit View Go Window Help)
    let labels = ["File", "Edit", "View", "Go", "Window", "Help"];
    let mut menus = [D2D_RECT_F::default(); 6];
    for (i, lbl) in labels.iter().enumerate() {
        let mw = (lbl.len() as f32 * 7.0 + 18.0) * dpi;
        menus[i] = D2D_RECT_F {
            left: x,
            top,
            right: x + mw,
            bottom: bot,
        };
        x = menus[i].right + s(1.0, dpi);
    }

    // Right side (right to left, matching macOS Tahoe 26 `frame_01..28`:
    // [Overflow] [Bridged Tray] [Wi-Fi] [Spotlight] [Control Center] [Battery] [Thu Jun 12  3:03 PM])
    let tray_gap = s((st.config.tray_icon_spacing as f32).clamp(4.0, 16.0) * 0.48, dpi);
    let mut rx = w - s(10.0, dpi);
    let clock_w = ((st.snapshot.clock_text.len() as f32 * 6.8 + 16.0) * dpi)
        .clamp(s(128.0, dpi), s(180.0, dpi));
    let clock = D2D_RECT_F {
        left: rx - clock_w,
        top,
        right: rx,
        bottom: bot,
    };
    rx = clock.left - s(4.0, dpi);

    let cc_w = s(28.0, dpi);
    let control_center = D2D_RECT_F {
        left: rx - cc_w,
        top,
        right: rx,
        bottom: bot,
    };
    rx = control_center.left - tray_gap;

    let spotlight = if st.config.enable_spotlight != 0 {
        let sw = s(26.0, dpi);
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

    let battery = if st.snapshot.battery_percent.is_some() {
        let bw = s(46.0, dpi);
        let r = D2D_RECT_F {
            left: rx - bw,
            top,
            right: rx,
            bottom: bot,
        };
        rx = r.left - tray_gap;
        Some(r)
    } else {
        None
    };

    // Bridged tray icons ordered right-to-left (Wi-Fi closest to Spotlight, matching Tahoe 26!)
    let all_bits = [
        (TRAY_BIT_WIFI, 21),
        (TRAY_BIT_BLUETOOTH, 25),
        (TRAY_BIT_VOLUME, 22),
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

    for (bit, id) in all_bits {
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
        let ow = s(20.0, dpi);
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
        spotlight,
        battery,
        control_center,
        clock,
    }
}

fn hit(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn open_shell_target(target: &str) {
    let mut wide: Vec<u16> = target.encode_utf16().collect();
    wide.push(0);
    unsafe {
        let _ = ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), None, None, SW_SHOW);
    }
}

fn build_system_menu_items(cfg: &GlassConfig) -> Vec<GlassMenuItem> {
    vec![
        GlassMenuItem {
            id: 1,
            label: "About GlassForge",
            shortcut: "Ctrl+Alt+G",
            checked: false,
            separator_after: false,
            danger: false,
        },
        GlassMenuItem {
            id: 20,
            label: "System Settings…",
            shortcut: "",
            checked: false,
            separator_after: false,
            danger: false,
        },
        GlassMenuItem {
            id: 3,
            label: "Spotlight Search…",
            shortcut: "Ctrl+Alt+Space",
            checked: false,
            separator_after: true,
            danger: false,
        },
        GlassMenuItem {
            id: 10,
            label: "Preset: Clear Glass",
            shortcut: "",
            checked: cfg.preset == PRESET_CLEAR,
            separator_after: false,
            danger: false,
        },
        GlassMenuItem {
            id: 11,
            label: "Preset: Tinted Mist",
            shortcut: "",
            checked: cfg.preset == PRESET_TINTED,
            separator_after: false,
            danger: false,
        },
        GlassMenuItem {
            id: 12,
            label: "Preset: Midnight Glass",
            shortcut: "",
            checked: cfg.preset == PRESET_MIDNIGHT,
            separator_after: true,
            danger: false,
        },
        GlassMenuItem {
            id: 14,
            label: "Icons: Default Color",
            shortcut: "",
            checked: cfg.icon_style == ICON_STYLE_DEFAULT,
            separator_after: false,
            danger: false,
        },
        GlassMenuItem {
            id: 15,
            label: "Icons: Dark Obsidian",
            shortcut: "",
            checked: cfg.icon_style == ICON_STYLE_DARK,
            separator_after: false,
            danger: false,
        },
        GlassMenuItem {
            id: 16,
            label: "Icons: Clear Liquid Glass",
            shortcut: "",
            checked: cfg.icon_style == ICON_STYLE_CLEAR,
            separator_after: false,
            danger: false,
        },
        GlassMenuItem {
            id: 17,
            label: "Icons: Tinted Glass",
            shortcut: "",
            checked: cfg.icon_style == ICON_STYLE_TINTED,
            separator_after: true,
            danger: false,
        },
        GlassMenuItem {
            id: 21,
            label: "Activity Monitor",
            shortcut: "",
            checked: false,
            separator_after: true,
            danger: false,
        },
        GlassMenuItem {
            id: 30,
            label: "Restore Windows 11 Shell",
            shortcut: "Ctrl+Alt+Shift+R",
            checked: false,
            separator_after: false,
            danger: false,
        },
        GlassMenuItem {
            id: 31,
            label: "Quit GlassForge",
            shortcut: "",
            checked: false,
            separator_after: false,
            danger: true,
        },
    ]
}

fn build_dropdown_items(idx: usize, cfg: &GlassConfig) -> Vec<GlassMenuItem> {
    match idx {
        0 => vec![
            GlassMenuItem { id: 25, label: "New Finder Window", shortcut: "Win+E", checked: false, separator_after: false, danger: false },
            GlassMenuItem { id: 26, label: "New Terminal Window", shortcut: "", checked: false, separator_after: true, danger: false },
            GlassMenuItem { id: 1, label: "Open GlassForge Workbench", shortcut: "Ctrl+Alt+G", checked: false, separator_after: false, danger: false },
        ],
        1 => vec![
            GlassMenuItem { id: 24, label: "Clipboard Settings…", shortcut: "", checked: false, separator_after: false, danger: false },
            GlassMenuItem { id: 23, label: "Personalization…", shortcut: "", checked: false, separator_after: false, danger: false },
        ],
        2 => vec![
            GlassMenuItem { id: 18, label: "Tahoe Transparent Menu Bar", shortcut: "", checked: cfg.menubar_transparent != 0, separator_after: true, danger: false },
            GlassMenuItem { id: 10, label: "Clear Glass Mode", shortcut: "", checked: cfg.preset == PRESET_CLEAR, separator_after: false, danger: false },
            GlassMenuItem { id: 11, label: "Tinted Mist Mode", shortcut: "", checked: cfg.preset == PRESET_TINTED, separator_after: false, danger: false },
            GlassMenuItem { id: 12, label: "Midnight Glass Mode", shortcut: "", checked: cfg.preset == PRESET_MIDNIGHT, separator_after: true, danger: false },
            GlassMenuItem { id: 2, label: "System Tray Manager…", shortcut: "", checked: false, separator_after: false, danger: false },
        ],
        3 => vec![
            GlassMenuItem { id: 28, label: "Desktop", shortcut: "", checked: false, separator_after: false, danger: false },
            GlassMenuItem { id: 29, label: "Documents", shortcut: "", checked: false, separator_after: false, danger: false },
            GlassMenuItem { id: 27, label: "Downloads", shortcut: "", checked: false, separator_after: true, danger: false },
            GlassMenuItem { id: 3, label: "Applications (Spotlight)", shortcut: "Ctrl+Alt+Space", checked: false, separator_after: false, danger: false },
        ],
        4 => vec![
            GlassMenuItem { id: 1, label: "GlassForge Workbench", shortcut: "Ctrl+Alt+G", checked: false, separator_after: false, danger: false },
            GlassMenuItem { id: 21, label: "Activity Monitor", shortcut: "", checked: false, separator_after: true, danger: false },
            GlassMenuItem { id: 30, label: "Restore Windows 11 Taskbar", shortcut: "Ctrl+Alt+Shift+R", checked: false, separator_after: false, danger: false },
        ],
        _ => vec![
            GlassMenuItem { id: 3, label: "Search with Spotlight", shortcut: "Ctrl+Alt+Space", checked: false, separator_after: true, danger: false },
            GlassMenuItem { id: 1, label: "GlassForge v2.1.0 Studio", shortcut: "", checked: false, separator_after: false, danger: false },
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
    wifi_ok: bool,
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
                let ty = cy - s(2.3, dpi);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: ty - h }, D2D_POINT_2F { x: cx + w, y: ty }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + w, y: ty }, D2D_POINT_2F { x: cx, y: ty + h }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: ty + h }, D2D_POINT_2F { x: cx - w, y: ty }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - w, y: ty }, D2D_POINT_2F { x: cx, y: ty - h }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - w, y: ty + s(3.1, dpi) }, D2D_POINT_2F { x: cx, y: ty + s(3.1, dpi) + h }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: ty + s(3.1, dpi) + h }, D2D_POINT_2F { x: cx + w, y: ty + s(3.1, dpi) }, b, stroke, None);
            }
            TRAY_BIT_WIFI => {
                let wy = cy + s(3.5, dpi);
                let col = if wifi_ok { fg } else { b };
                canvas.rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F { x: cx, y: wy },
                        radiusX: s(1.4, dpi),
                        radiusY: s(1.4, dpi),
                    },
                    col,
                );
                for (i, span) in [(1, 4.0f32), (2, 6.8f32)] {
                    let ya = wy - s(i as f32 * 2.8, dpi);
                    let half = s(span, dpi);
                    canvas.rt.DrawLine(D2D_POINT_2F { x: cx - half, y: ya + s(0.9, dpi) }, D2D_POINT_2F { x: cx, y: ya - s(1.1, dpi) }, col, stroke, None);
                    canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: ya - s(1.1, dpi) }, D2D_POINT_2F { x: cx + half, y: ya + s(0.9, dpi) }, col, stroke, None);
                }
            }
            TRAY_BIT_VOLUME => {
                let sx = cx - s(4.5, dpi);
                canvas.rt.FillRectangle(
                    &D2D_RECT_F {
                        left: sx,
                        top: cy - s(2.1, dpi),
                        right: sx + s(3.0, dpi),
                        bottom: cy + s(2.1, dpi),
                    },
                    fg,
                );
                canvas.rt.DrawLine(D2D_POINT_2F { x: sx + s(2.6, dpi), y: cy - s(2.0, dpi) }, D2D_POINT_2F { x: sx + s(6.0, dpi), y: cy - s(4.4, dpi) }, fg, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: sx + s(6.0, dpi), y: cy - s(4.4, dpi) }, D2D_POINT_2F { x: sx + s(6.0, dpi), y: cy + s(4.4, dpi) }, fg, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: sx + s(6.0, dpi), y: cy + s(4.4, dpi) }, D2D_POINT_2F { x: sx + s(2.6, dpi), y: cy + s(2.0, dpi) }, fg, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + s(3.8, dpi), y: cy - s(2.7, dpi) }, D2D_POINT_2F { x: cx + s(3.8, dpi), y: cy + s(2.7, dpi) }, b, stroke, None);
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
                let h = s(5.2, dpi);
                let w = s(3.2, dpi);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: cy - h }, D2D_POINT_2F { x: cx, y: cy + h }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: cy - h }, D2D_POINT_2F { x: cx + w, y: cy - h * 0.45 }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + w, y: cy - h * 0.45 }, D2D_POINT_2F { x: cx - w, y: cy + h * 0.45 }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - w, y: cy - h * 0.45 }, D2D_POINT_2F { x: cx + w, y: cy + h * 0.45 }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + w, y: cy + h * 0.45 }, D2D_POINT_2F { x: cx, y: cy + h }, b, stroke, None);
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
        // Authentic macOS Tahoe 26 completely transparent borderless Menu Bar (`frame_01..28`):
        // Ultra-delicate top-down legibility feather (zero bar seam, zero bottom hairline!)
        let feather = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: D2D1_COLOR_F {
                    r: 0.02,
                    g: 0.06,
                    b: 0.14,
                    a: 0.24,
                },
            },
            D2D1_GRADIENT_STOP {
                position: 0.65,
                color: D2D1_COLOR_F {
                    r: 0.02,
                    g: 0.06,
                    b: 0.14,
                    a: 0.08,
                },
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: D2D1_COLOR_F {
                    r: 0.02,
                    g: 0.06,
                    b: 0.14,
                    a: 0.01,
                },
            },
        ];
        if let Ok(grad) = canvas.vertical_gradient(0.0, hf, &feather) {
            unsafe {
                canvas.rt.FillRectangle(
                    &D2D_RECT_F {
                        left: 0.0,
                        top: 0.0,
                        right: wf,
                        bottom: hf,
                    },
                    &grad,
                );
            }
        }
    } else {
        // Frosted Liquid Glass Menu Bar mode
        let (pr, pg, pb) = st.config.effective_rgb();
        let alpha = ((st.config.effective_opacity_percent() as f32 / 100.0) * 0.72).clamp(0.32, 0.90);
        if let Ok(bg) = canvas.solid_brush(pr as f32 / 255.0, pg as f32 / 255.0, pb as f32 / 255.0, alpha) {
            unsafe {
                canvas.rt.FillRectangle(
                    &D2D_RECT_F {
                        left: 0.0,
                        top: 0.0,
                        right: wf,
                        bottom: hf,
                    },
                    &bg,
                );
            }
        }
        if let Ok(rim) = canvas.solid_brush(1.0, 1.0, 1.0, if is_dark { 0.16 } else { 0.45 }) {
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
    let (fg_r, fg_g, fg_b) = if dark_text {
        (0.08, 0.10, 0.14)
    } else {
        (1.0, 1.0, 1.0)
    };
    let (acc_r, acc_g, acc_b) = st.config.accent_rgb_f(!dark_text);
    let hover_a = (if dark_text { 0.16 } else { 0.24 }) * st.hover_alpha.clamp(0.0, 1.0);
    let hover_rim_a = (if dark_text { 0.28 } else { 0.48 }) * st.hover_alpha.clamp(0.0, 1.0);

    if let (
        Ok(fg_brush),
        Ok(muted_brush),
        Ok(hover_brush),
        Ok(hover_rim),
        Ok(accent_brush),
        Ok(bold_fmt),
        Ok(reg_fmt),
        Ok(clock_fmt),
    ) = (
        canvas.solid_brush(fg_r, fg_g, fg_b, 0.98),
        canvas.solid_brush(fg_r, fg_g, fg_b, 0.92),
        canvas.solid_brush(1.0, 1.0, 1.0, hover_a),
        canvas.solid_brush(1.0, 1.0, 1.0, hover_rim_a),
        canvas.solid_brush(acc_r, acc_g, acc_b, 0.98),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(12.5, dpi),
            DWRITE_FONT_WEIGHT_BOLD,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(12.5, dpi),
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(12.0, dpi),
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_TEXT_ALIGNMENT_TRAILING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
    ) {
        // Liquid Glass capsule hover pill (`b_433.0s`, `b_388.6s`)
        let draw_hover = |id: i32, rect: D2D_RECT_F| {
            if st.hover_item == id && st.hover_alpha > 0.02 {
                let rad = (rect.bottom - rect.top) * 0.5;
                let rr = D2D1_ROUNDED_RECT {
                    rect,
                    radiusX: rad,
                    radiusY: rad,
                };
                unsafe {
                    canvas.rt.FillRoundedRectangle(&rr, &hover_brush);
                    canvas.rt.DrawRoundedRectangle(&rr, &hover_rim, 1.0, None);
                }
            }
        };

        // 0: Tahoe Liquid Glass Emblem
        draw_hover(0, layout.logo);
        let cx = (layout.logo.left + layout.logo.right) * 0.5;
        let cy = (layout.logo.top + layout.logo.bottom) * 0.5;
        unsafe {
            canvas.rt.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx, y: cy },
                    radiusX: s(6.2, dpi),
                    radiusY: s(6.2, dpi),
                },
                &fg_brush,
                1.5 * dpi,
                None,
            );
            canvas.rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx, y: cy },
                    radiusX: s(2.7, dpi),
                    radiusY: s(2.7, dpi),
                },
                &fg_brush,
            );
        }

        // 1: Active App Name
        draw_hover(1, layout.app_name);
        canvas.draw_text_shadowed(
            &st.snapshot.active_app,
            &bold_fmt,
            layout.app_name,
            &fg_brush,
            shadow_a,
            dpi,
        );

        // 2..7: File Edit View Go Window Help
        let labels = ["File", "Edit", "View", "Go", "Window", "Help"];
        for (i, lbl) in labels.iter().enumerate() {
            draw_hover((2 + i) as i32, layout.menus[i]);
            canvas.draw_text_shadowed(lbl, &reg_fmt, layout.menus[i], &muted_brush, shadow_a, dpi);
        }

        // Overflow chevron button (id 19)
        if let Some(ov) = layout.overflow_btn {
            draw_hover(19, ov);
            let chevron = if st.overflow_expanded { "›" } else { "‹" };
            canvas.draw_text_shadowed(chevron, &bold_fmt, ov, &muted_brush, shadow_a, dpi);
        }

        // Bridged System Tray Icons (20..25)
        let mono = st.config.tray_monochrome != 0;
        for slot in &layout.tray_slots {
            draw_hover(slot.id, slot.rect);
            draw_tray_glyph(
                canvas,
                slot.bit,
                slot.rect,
                dpi,
                &fg_brush,
                &accent_brush,
                mono,
                st.snapshot.wifi_connected,
            );
        }

        // 11: Battery
        if let (Some(b_rect), Some(pct)) = (layout.battery, st.snapshot.battery_percent) {
            draw_hover(11, b_rect);
            let txt = if st.snapshot.battery_charging {
                format!("{}%⚡", pct)
            } else {
                format!("{}%", pct)
            };
            if let Ok(bfmt) = canvas.text_format(
                w!("Segoe UI Variable Text"),
                s(11.5, dpi),
                DWRITE_FONT_WEIGHT_MEDIUM,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            ) {
                canvas.draw_text_shadowed(
                    &txt,
                    &bfmt,
                    D2D_RECT_F {
                        left: b_rect.left + s(3.0, dpi),
                        top: b_rect.top,
                        right: b_rect.right,
                        bottom: b_rect.bottom,
                    },
                    &fg_brush,
                    shadow_a,
                    dpi,
                );
            }
        }

        // 14: Spotlight Magnifying Glass (`frame_01..28`)
        if let Some(sp) = layout.spotlight {
            draw_hover(14, sp);
            let sx = (sp.left + sp.right) * 0.5 - s(1.0, dpi);
            let sy = (sp.top + sp.bottom) * 0.5 - s(1.0, dpi);
            unsafe {
                canvas.rt.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F { x: sx, y: sy },
                        radiusX: s(4.8, dpi),
                        radiusY: s(4.8, dpi),
                    },
                    &fg_brush,
                    1.5 * dpi,
                    None,
                );
                canvas.rt.DrawLine(
                    D2D_POINT_2F {
                        x: sx + s(3.5, dpi),
                        y: sy + s(3.5, dpi),
                    },
                    D2D_POINT_2F {
                        x: sx + s(6.6, dpi),
                        y: sy + s(6.6, dpi),
                    },
                    &fg_brush,
                    1.6 * dpi,
                    None,
                );
            }
        }

        // 12: macOS Tahoe 26 Control Center Dual-Toggle Icon (`frame_25`)
        draw_hover(12, layout.control_center);
        let ccx = (layout.control_center.left + layout.control_center.right) * 0.5;
        let ccy = (layout.control_center.top + layout.control_center.bottom) * 0.5;
        let pill_w = s(12.5, dpi);
        let pill_h = s(4.6, dpi);
        let top_pill = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: ccx - pill_w * 0.5,
                top: ccy - pill_h - s(1.2, dpi),
                right: ccx + pill_w * 0.5,
                bottom: ccy - s(1.2, dpi),
            },
            radiusX: pill_h * 0.5,
            radiusY: pill_h * 0.5,
        };
        let bot_pill = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: ccx - pill_w * 0.5,
                top: ccy + s(1.2, dpi),
                right: ccx + pill_w * 0.5,
                bottom: ccy + pill_h + s(1.2, dpi),
            },
            radiusX: pill_h * 0.5,
            radiusY: pill_h * 0.5,
        };
        unsafe {
            canvas.rt.DrawRoundedRectangle(&top_pill, &fg_brush, 1.25 * dpi, None);
            canvas.rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F {
                        x: top_pill.rect.right - pill_h * 0.5,
                        y: (top_pill.rect.top + top_pill.rect.bottom) * 0.5,
                    },
                    radiusX: pill_h * 0.48,
                    radiusY: pill_h * 0.48,
                },
                &fg_brush,
            );
            canvas.rt.DrawRoundedRectangle(&bot_pill, &fg_brush, 1.25 * dpi, None);
            canvas.rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F {
                        x: bot_pill.rect.left + pill_h * 0.5,
                        y: (bot_pill.rect.top + bot_pill.rect.bottom) * 0.5,
                    },
                    radiusX: pill_h * 0.48,
                    radiusY: pill_h * 0.48,
                },
                &fg_brush,
            );
        }

        // 13: Live macOS Tahoe 26 Date & Time (`Thu Jun 12  3:03 PM`)
        draw_hover(13, layout.clock);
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
                let prev = if track_fg {
                    st.snapshot.active_app.as_str()
                } else {
                    "Finder"
                };
                let mut next = query_system_snapshot(prev);
                if !track_fg {
                    next.active_app = "Finder".to_string();
                }
                let changed = next.active_app != st.snapshot.active_app
                    || next.clock_text != st.snapshot.clock_text
                    || next.wifi_connected != st.snapshot.wifi_connected
                    || next.battery_percent != st.snapshot.battery_percent;
                st.snapshot = next;
                if let Some(cc) = &st.control_center {
                    cc.update(st.config, st.snapshot.clone());
                }
                if changed {
                    render_menubar(hwnd, st);
                }
            } else if wparam.0 == TIMER_HOVER_ANIM {
                let target = if st.hover_item >= 0 { 1.0 } else { 0.0 };
                st.hover_alpha += (target - st.hover_alpha) * 0.35;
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
                if let Some(sp) = &st.spotlight {
                    sp.update_config(st.config);
                }
                render_menubar(hwnd, st);
            }
            LRESULT(0)
        }
        WM_MENUBAR_SPOTLIGHT => {
            if let Some(cc) = &st.control_center {
                cc.hide();
            }
            if let Some(gm) = &st.glass_menu {
                gm.hide();
            }
            if let Some(sp) = &st.spotlight {
                sp.toggle(st.config);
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
            if let Some(cc) = &st.control_center {
                cc.hide();
            }
            if let Some(gm) = &st.glass_menu {
                gm.hide();
            }
            if let Some(sp) = &st.spotlight {
                sp.hide();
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
            } else if layout.battery.as_ref().is_some_and(|r| hit(r, x, y)) {
                idx = 11;
            } else if layout.spotlight.as_ref().is_some_and(|r| hit(r, x, y)) {
                idx = 14;
            } else if hit(&layout.control_center, x, y) {
                idx = 12;
            } else if hit(&layout.clock, x, y) {
                idx = 13;
            }

            if idx != st.hover_item {
                st.hover_item = idx;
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

            if hit(&layout.logo, x, y) || hit(&layout.app_name, x, y) {
                if let Some(cc) = &st.control_center {
                    cc.hide();
                }
                if let Some(gm) = &st.glass_menu {
                    if gm.is_visible() {
                        gm.hide();
                    } else {
                        gm.show_menu(
                            st.config,
                            build_system_menu_items(&st.config),
                            st.screen_x + layout.logo.left as i32,
                            anchor_y,
                            st.screen_w,
                        );
                    }
                }
            } else if let Some(mi) = layout.menus.iter().position(|r| hit(r, x, y)) {
                if let Some(cc) = &st.control_center {
                    cc.hide();
                }
                if let Some(gm) = &st.glass_menu {
                    gm.show_menu(
                        st.config,
                        build_dropdown_items(mi, &st.config),
                        st.screen_x + layout.menus[mi].left as i32,
                        anchor_y,
                        st.screen_w,
                    );
                }
            } else if layout.overflow_btn.as_ref().is_some_and(|r| hit(r, x, y)) {
                st.overflow_expanded = !st.overflow_expanded;
                render_menubar(hwnd, st);
            } else if let Some(slot) = layout.tray_slots.iter().find(|s| hit(&s.rect, x, y)) {
                match slot.bit {
                    TRAY_BIT_GLASSFORGE => dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0),
                    TRAY_BIT_WIFI => {
                        if let Some(cc) = &st.control_center {
                            cc.hide();
                        }
                        if let Some(gm) = &st.glass_menu {
                            if gm.is_visible() {
                                gm.hide();
                            } else {
                                gm.show_wifi_popover(
                                    st.config,
                                    st.snapshot.wifi_connected,
                                    st.screen_x + slot.rect.right as i32,
                                    anchor_y,
                                    st.screen_w,
                                );
                            }
                        }
                    }
                    TRAY_BIT_VOLUME => open_shell_target("ms-settings:sound"),
                    TRAY_BIT_SECURITY => open_shell_target("windowsdefender:"),
                    TRAY_BIT_ONEDRIVE => open_shell_target("ms-settings:sync"),
                    TRAY_BIT_BLUETOOTH => open_shell_target("ms-settings:bluetooth"),
                    _ => {}
                }
            } else if layout.battery.as_ref().is_some_and(|r| hit(r, x, y)) {
                open_shell_target("ms-settings:powersleep");
            } else if layout.spotlight.as_ref().is_some_and(|r| hit(r, x, y)) {
                if let Some(cc) = &st.control_center {
                    cc.hide();
                }
                if let Some(gm) = &st.glass_menu {
                    gm.hide();
                }
                if let Some(sp) = &st.spotlight {
                    sp.toggle(st.config);
                }
            } else if hit(&layout.control_center, x, y) {
                if let Some(gm) = &st.glass_menu {
                    gm.hide();
                }
                if let Some(sp) = &st.spotlight {
                    sp.hide();
                }
                if let Some(cc) = &st.control_center {
                    cc.toggle(st.screen_x + st.screen_w, anchor_y);
                }
            } else if hit(&layout.clock, x, y) {
                open_shell_target("ms-settings:dateandtime");
            }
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
