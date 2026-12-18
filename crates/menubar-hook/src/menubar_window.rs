use std::mem::size_of;
use std::sync::OnceLock;

use glassforge_common::dwm::apply_overlay_acrylic;
use glassforge_common::graphics::GlassCanvas;
use glassforge_common::taskbar::{
    compute_tahoe_menubar_height, compute_tahoe_work_area, fit_all_open_windows_to_work_area,
    get_primary_monitor_info, get_work_area,
};
use glassforge_common::{
    GlassConfig, HOST_ACTION_OPEN_STUDIO, HOST_ACTION_OPEN_TRAY_MANAGER, HOST_ACTION_QUIT_APP,
    HOST_ACTION_RESTORE_SHELL, HOST_ACTION_SET_PRESET, HOST_ACTION_TOGGLE_CLEAR_ICONS,
    PRESET_CLEAR, PRESET_MIDNIGHT, PRESET_TINTED, TRAY_BIT_BLUETOOTH, TRAY_BIT_GLASSFORGE,
    TRAY_BIT_ONEDRIVE, TRAY_BIT_SECURITY, TRAY_BIT_VOLUME, TRAY_BIT_WIFI,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{D2D1_ELLIPSE, D2D1_ROUNDED_RECT};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, InvalidateRect, PAINTSTRUCT};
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
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    GetClientRect, GetWindowLongPtrW, GetWindowRect, KillTimer, LoadCursorW, PostMessageW,
    PostQuitMessage, RegisterClassW, SetForegroundWindow, SetTimer, SetWindowLongPtrW,
    SetWindowPos, TrackPopupMenu, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW,
    MF_CHECKED, MF_SEPARATOR, MF_STRING, SWP_NOACTIVATE, SW_SHOW, TPM_LEFTALIGN, TPM_RETURNCMD,
    TPM_TOPALIGN, WM_APP, WM_DESTROY, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_NULL, WM_PAINT, WM_TIMER,
    WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};

use crate::control_center::ControlCenterWindow;
use crate::dispatch_host_action;
use crate::system_info::{query_system_snapshot, SystemSnapshot};

pub const WM_MENUBAR_UPDATE: u32 = WM_APP + 10;
pub const WM_MENUBAR_STOP: u32 = WM_APP + 11;
const WM_APPBAR_CALLBACK: u32 = WM_APP + 12;

const MENUBAR_CLASS: PCWSTR = w!("GlassForgeMenuBarWnd");
const TIMER_REFRESH: usize = 101;
static CLASS_REG: OnceLock<()> = OnceLock::new();

pub struct MenuBarState {
    pub config: GlassConfig,
    snapshot: SystemSnapshot,
    dpi_scale: f32,
    screen_w: i32,
    bar_h: i32,
    appbar_registered: bool,
    canvas: Option<GlassCanvas>,
    control_center: Option<ControlCenterWindow>,
    hover_item: i32,
    overflow_expanded: bool,
}

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

/// Registers `GlassForgeMenuBarWnd` as a real native Windows Top AppBar (`ABE_TOP`) so Windows
/// reserves the exact 30px (DPI-scaled) top edge and all maximized/opened apps sit cleanly below it.
unsafe fn register_or_position_top_appbar(hwnd: HWND, st: &mut MenuBarState) {
    let mon = get_primary_monitor_info();
    let dpi = mon.dpi_scale.clamp(1.0, 2.5);
    let bar_h = compute_tahoe_menubar_height(dpi);
    st.dpi_scale = dpi;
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

    let _ = SetWindowPos(
        hwnd,
        HWND_TOPMOST,
        target_rc.left,
        target_rc.top,
        (target_rc.right - target_rc.left).max(320),
        (target_rc.bottom - target_rc.top).max(bar_h),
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
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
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

        let boxed = Box::new(MenuBarState {
            config: initial_config,
            snapshot,
            dpi_scale: dpi,
            screen_w: mon.width,
            bar_h,
            appbar_registered: false,
            canvas: GlassCanvas::new().ok(),
            control_center: cc,
            hover_item: -1,
            overflow_expanded: false,
        });
        let raw_ptr = Box::into_raw(boxed);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw_ptr as isize);

        apply_overlay_acrylic(hwnd, &initial_config, 0.78, false);
        register_or_position_top_appbar(hwnd, &mut *raw_ptr);
        fit_all_open_windows_to_work_area(compute_tahoe_work_area(true));
        let _ = SetTimer(hwnd, TIMER_REFRESH, 500, None);
        let _ = InvalidateRect(hwnd, None, false);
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
    menus: [D2D_RECT_F; 4],
    overflow_btn: Option<D2D_RECT_F>,
    tray_slots: Vec<TraySlot>,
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
        right: x + s(30.0, dpi),
        bottom: bot,
    };
    x = logo.right + s(4.0, dpi);

    let app_w = ((st.snapshot.active_app.len() as f32 * 7.8 + 18.0) * dpi)
        .clamp(s(62.0, dpi), s(165.0, dpi));
    let app_name = D2D_RECT_F {
        left: x,
        top,
        right: x + app_w,
        bottom: bot,
    };
    x = app_name.right + s(4.0, dpi);

    let labels = ["File", "Edit", "View", "Window"];
    let mut menus = [D2D_RECT_F::default(); 4];
    for (i, lbl) in labels.iter().enumerate() {
        let mw = (lbl.len() as f32 * 7.2 + 18.0) * dpi;
        menus[i] = D2D_RECT_F {
            left: x,
            top,
            right: x + mw,
            bottom: bot,
        };
        x = menus[i].right + s(2.0, dpi);
    }

    // Right side (right to left)
    let tray_gap = s((st.config.tray_icon_spacing as f32).clamp(4.0, 16.0) * 0.5, dpi);
    let mut rx = w - s(10.0, dpi);
    let clock_w = s(98.0, dpi);
    let clock = D2D_RECT_F {
        left: rx - clock_w,
        top,
        right: rx,
        bottom: bot,
    };
    rx = clock.left - s(4.0, dpi);

    let cc_w = s(30.0, dpi);
    let control_center = D2D_RECT_F {
        left: rx - cc_w,
        top,
        right: rx,
        bottom: bot,
    };
    rx = control_center.left - tray_gap;

    let battery = if st.snapshot.battery_percent.is_some() {
        let bw = s(48.0, dpi);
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

    // Bridged tray icons ordered right-to-left (Bluetooth, OneDrive, Security, Volume, Wi-Fi, GlassForge)
    let all_bits = [
        (TRAY_BIT_BLUETOOTH, 25),
        (TRAY_BIT_ONEDRIVE, 24),
        (TRAY_BIT_SECURITY, 23),
        (TRAY_BIT_VOLUME, 22),
        (TRAY_BIT_WIFI, 21),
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

fn show_tahoe_system_menu(hwnd: HWND, st: &MenuBarState, anchor_x: i32, anchor_y: i32) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        let _ = AppendMenuW(menu, MF_STRING, 1, w!("Open GlassForge Workbench"));
        let _ = AppendMenuW(menu, MF_STRING, 2, w!("System Tray & Quick Toggles..."));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);

        let clear_flags = if st.config.preset == PRESET_CLEAR {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let mist_flags = if st.config.preset == PRESET_TINTED {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let mid_flags = if st.config.preset == PRESET_MIDNIGHT {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let _ = AppendMenuW(menu, clear_flags, 10, w!("Preset: Clear Glass"));
        let _ = AppendMenuW(menu, mist_flags, 11, w!("Preset: Tinted Mist"));
        let _ = AppendMenuW(menu, mid_flags, 12, w!("Preset: Midnight Glass"));

        let icon_flags = if st.config.clear_glass_icons != 0 {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let _ = AppendMenuW(menu, icon_flags, 13, w!("Clear Glass App Icons"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_STRING, 20, w!("System Settings..."));
        let _ = AppendMenuW(menu, MF_STRING, 21, w!("Activity Monitor (Task Manager)"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_STRING, 30, w!("Restore Windows 11 Shell"));
        let _ = AppendMenuW(menu, MF_STRING, 31, w!("Quit GlassForge"));

        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
            anchor_x,
            anchor_y,
            0,
            hwnd,
            None,
        )
        .0 as u32;
        let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);

        match cmd {
            1 => dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0),
            2 => dispatch_host_action(HOST_ACTION_OPEN_TRAY_MANAGER, 0),
            10 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_CLEAR),
            11 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_TINTED),
            12 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_MIDNIGHT),
            13 => dispatch_host_action(HOST_ACTION_TOGGLE_CLEAR_ICONS, 0),
            20 => open_shell_target("ms-settings:"),
            21 => open_shell_target("taskmgr.exe"),
            30 => dispatch_host_action(HOST_ACTION_RESTORE_SHELL, 0),
            31 => dispatch_host_action(HOST_ACTION_QUIT_APP, 0),
            _ => {}
        }
    }
}

fn show_dropdown_menu(hwnd: HWND, idx: usize, anchor_x: i32, anchor_y: i32) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        match idx {
            0 => {
                let _ = AppendMenuW(menu, MF_STRING, 101, w!("New Finder Window"));
                let _ = AppendMenuW(menu, MF_STRING, 102, w!("New Terminal Window"));
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
                let _ = AppendMenuW(menu, MF_STRING, 103, w!("Open GlassForge Workbench"));
            }
            1 => {
                let _ = AppendMenuW(menu, MF_STRING, 201, w!("Clipboard Settings"));
                let _ = AppendMenuW(menu, MF_STRING, 202, w!("Personalization"));
            }
            2 => {
                let _ = AppendMenuW(menu, MF_STRING, 301, w!("Clear Glass Mode"));
                let _ = AppendMenuW(menu, MF_STRING, 302, w!("Tinted Mist Mode"));
                let _ = AppendMenuW(menu, MF_STRING, 303, w!("Midnight Glass Mode"));
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
                let _ = AppendMenuW(menu, MF_STRING, 304, w!("Toggle Clear Glass Icons"));
                let _ = AppendMenuW(menu, MF_STRING, 305, w!("System Tray Manager..."));
            }
            _ => {
                let _ = AppendMenuW(menu, MF_STRING, 401, w!("Open GlassForge Workbench"));
                let _ = AppendMenuW(menu, MF_STRING, 402, w!("Task Manager"));
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
                let _ = AppendMenuW(menu, MF_STRING, 403, w!("Restore Windows 11 Taskbar"));
            }
        }
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
            anchor_x,
            anchor_y,
            0,
            hwnd,
            None,
        )
        .0 as u32;
        let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);

        match cmd {
            101 => open_shell_target("explorer.exe"),
            102 => open_shell_target("wt.exe"),
            103 | 401 => dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0),
            201 => open_shell_target("ms-settings:clipboard"),
            202 => open_shell_target("ms-settings:personalization"),
            301 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_CLEAR),
            302 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_TINTED),
            303 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_MIDNIGHT),
            304 => dispatch_host_action(HOST_ACTION_TOGGLE_CLEAR_ICONS, 0),
            305 => dispatch_host_action(HOST_ACTION_OPEN_TRAY_MANAGER, 0),
            402 => open_shell_target("taskmgr.exe"),
            403 => dispatch_host_action(HOST_ACTION_RESTORE_SHELL, 0),
            _ => {}
        }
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
    let stroke = 1.35 * dpi;
    let b = if monochrome { fg } else { accent };

    unsafe {
        match bit {
            TRAY_BIT_GLASSFORGE => {
                let w = s(5.5, dpi);
                let h = s(2.4, dpi);
                let ty = cy - s(2.4, dpi);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: ty - h }, D2D_POINT_2F { x: cx + w, y: ty }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + w, y: ty }, D2D_POINT_2F { x: cx, y: ty + h }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: ty + h }, D2D_POINT_2F { x: cx - w, y: ty }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - w, y: ty }, D2D_POINT_2F { x: cx, y: ty - h }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - w, y: ty + s(3.2, dpi) }, D2D_POINT_2F { x: cx, y: ty + s(3.2, dpi) + h }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: ty + s(3.2, dpi) + h }, D2D_POINT_2F { x: cx + w, y: ty + s(3.2, dpi) }, b, stroke, None);
            }
            TRAY_BIT_WIFI => {
                let wy = cy + s(3.2, dpi);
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
                // Speaker trapezoid + sound wave
                let sx = cx - s(4.5, dpi);
                canvas.rt.FillRectangle(
                    &D2D_RECT_F {
                        left: sx,
                        top: cy - s(2.2, dpi),
                        right: sx + s(3.2, dpi),
                        bottom: cy + s(2.2, dpi),
                    },
                    fg,
                );
                canvas.rt.DrawLine(D2D_POINT_2F { x: sx + s(2.8, dpi), y: cy - s(2.0, dpi) }, D2D_POINT_2F { x: sx + s(6.2, dpi), y: cy - s(4.6, dpi) }, fg, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: sx + s(6.2, dpi), y: cy - s(4.6, dpi) }, D2D_POINT_2F { x: sx + s(6.2, dpi), y: cy + s(4.6, dpi) }, fg, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: sx + s(6.2, dpi), y: cy + s(4.6, dpi) }, D2D_POINT_2F { x: sx + s(2.8, dpi), y: cy + s(2.0, dpi) }, fg, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + s(3.8, dpi), y: cy - s(2.8, dpi) }, D2D_POINT_2F { x: cx + s(3.8, dpi), y: cy + s(2.8, dpi) }, b, stroke, None);
            }
            TRAY_BIT_SECURITY => {
                // Shield outline
                let w = s(4.6, dpi);
                let h = s(5.6, dpi);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: cy - h }, D2D_POINT_2F { x: cx + w, y: cy - h * 0.55 }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + w, y: cy - h * 0.55 }, D2D_POINT_2F { x: cx + w * 0.8, y: cy + h * 0.35 }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + w * 0.8, y: cy + h * 0.35 }, D2D_POINT_2F { x: cx, y: cy + h }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: cy + h }, D2D_POINT_2F { x: cx - w * 0.8, y: cy + h * 0.35 }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - w * 0.8, y: cy + h * 0.35 }, D2D_POINT_2F { x: cx - w, y: cy - h * 0.55 }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - w, y: cy - h * 0.55 }, D2D_POINT_2F { x: cx, y: cy - h }, b, stroke, None);
            }
            TRAY_BIT_ONEDRIVE => {
                // Cloud pill
                let r = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: cx - s(5.6, dpi),
                        top: cy - s(1.6, dpi),
                        right: cx + s(5.6, dpi),
                        bottom: cy + s(4.0, dpi),
                    },
                    radiusX: s(2.8, dpi),
                    radiusY: s(2.8, dpi),
                };
                canvas.rt.DrawRoundedRectangle(&r, fg, stroke, None);
                canvas.rt.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: D2D_POINT_2F { x: cx - s(1.0, dpi), y: cy - s(2.2, dpi) },
                        radiusX: s(3.2, dpi),
                        radiusY: s(2.6, dpi),
                    },
                    fg,
                    stroke,
                    None,
                );
            }
            _ => {
                // Bluetooth rune
                let h = s(5.4, dpi);
                let w = s(3.4, dpi);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: cy - h }, D2D_POINT_2F { x: cx, y: cy + h }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: cy - h }, D2D_POINT_2F { x: cx + w, y: cy - h * 0.45 }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + w, y: cy - h * 0.45 }, D2D_POINT_2F { x: cx - w, y: cy + h * 0.45 }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - w, y: cy - h * 0.45 }, D2D_POINT_2F { x: cx + w, y: cy + h * 0.45 }, b, stroke, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + w, y: cy + h * 0.45 }, D2D_POINT_2F { x: cx, y: cy + h }, b, stroke, None);
            }
        }
    }
}

fn paint_menubar(hwnd: HWND, st: &mut MenuBarState) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);

    let layout = compute_layout(st, w as f32, h as f32);

    if let Some(canvas) = st.canvas.as_mut() {
        if canvas.begin_draw(w, h) {
            let wf = w as f32;
            let hf = h as f32;
            let dpi = st.dpi_scale;
            let is_dark = st.config.effective_is_dark();

            let dark_text = !is_dark && st.config.preset == PRESET_TINTED;
            let eff_opacity = st.config.effective_opacity_percent();
            let bg_alpha = ((eff_opacity as f32 / 100.0) * 0.68).clamp(0.28, 0.88);
            // Exact GlassForge palette: surface-variant #DAE6D7 (light tinted) vs dark surface #111415
            let bg_brush = if dark_text {
                canvas.solid_brush(0.855, 0.902, 0.843, bg_alpha)
            } else {
                canvas.solid_brush(0.067, 0.078, 0.082, bg_alpha)
            };
            if let Ok(bg) = bg_brush {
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

            let hairline_alpha = if dark_text { 0.42 } else { 0.20 };
            // outline-variant #BECABC on light tinted, dark outline-variant #3F493F / subtle specular on dark
            if let Ok(line_brush) = canvas.solid_brush(0.745, 0.792, 0.737, hairline_alpha) {
                unsafe {
                    canvas.rt.DrawLine(
                        D2D_POINT_2F { x: 0.0, y: hf - 0.5 },
                        D2D_POINT_2F { x: wf, y: hf - 0.5 },
                        &line_brush,
                        1.0,
                        None,
                    );
                }
            }

            // Exact GlassForge text tokens: light on-surface #191C1D vs dark on-surface #E1E3E4
            let (fg_r, fg_g, fg_b) = if dark_text {
                (0.098, 0.110, 0.114)
            } else {
                (0.882, 0.890, 0.894)
            };
            let (acc_r, acc_g, acc_b) = st.config.accent_rgb_f(!dark_text);
            let hover_alpha = if dark_text { 0.12 } else { 0.16 };

            if let (
                Ok(fg_brush),
                Ok(muted_brush),
                Ok(hover_brush),
                Ok(accent_brush),
                Ok(bold_fmt),
                Ok(reg_fmt),
                Ok(clock_fmt),
            ) = (
                canvas.solid_brush(fg_r, fg_g, fg_b, 0.96),
                canvas.solid_brush(fg_r, fg_g, fg_b, 0.82),
                canvas.solid_brush(fg_r, fg_g, fg_b, hover_alpha),
                canvas.solid_brush(acc_r, acc_g, acc_b, 0.96),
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
                let draw_hover = |id: i32, rect: D2D_RECT_F| {
                    if st.hover_item == id {
                        unsafe {
                            canvas.rt.FillRoundedRectangle(
                                &D2D1_ROUNDED_RECT {
                                    rect,
                                    radiusX: s(6.0, dpi),
                                    radiusY: s(6.0, dpi),
                                },
                                &hover_brush,
                            );
                        }
                    }
                };

                // 0: Tahoe Liquid Glass Prism Emblem
                draw_hover(0, layout.logo);
                let cx = (layout.logo.left + layout.logo.right) * 0.5;
                let cy = (layout.logo.top + layout.logo.bottom) * 0.5;
                unsafe {
                    canvas.rt.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F { x: cx, y: cy },
                            radiusX: s(6.5, dpi),
                            radiusY: s(6.5, dpi),
                        },
                        &fg_brush,
                        1.5 * dpi,
                        None,
                    );
                    canvas.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F { x: cx, y: cy },
                            radiusX: s(3.0, dpi),
                            radiusY: s(3.0, dpi),
                        },
                        &accent_brush,
                    );
                }

                // 1: Active App Name
                draw_hover(1, layout.app_name);
                canvas.draw_text(&st.snapshot.active_app, &bold_fmt, layout.app_name, &fg_brush);

                // 2..5: Menus
                let labels = ["File", "Edit", "View", "Window"];
                for (i, lbl) in labels.iter().enumerate() {
                    draw_hover((2 + i) as i32, layout.menus[i]);
                    canvas.draw_text(lbl, &reg_fmt, layout.menus[i], &muted_brush);
                }

                // Overflow chevron button (id 19)
                if let Some(ov) = layout.overflow_btn {
                    draw_hover(19, ov);
                    let chevron = if st.overflow_expanded { "›" } else { "‹" };
                    canvas.draw_text(chevron, &bold_fmt, ov, &muted_brush);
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
                        canvas.draw_text(
                            &txt,
                            &bfmt,
                            D2D_RECT_F {
                                left: b_rect.left + s(4.0, dpi),
                                top: b_rect.top,
                                right: b_rect.right,
                                bottom: b_rect.bottom,
                            },
                            &fg_brush,
                        );
                    }
                }

                // 12: Control Center icon
                draw_hover(12, layout.control_center);
                let ccx = (layout.control_center.left + layout.control_center.right) * 0.5;
                let ccy = (layout.control_center.top + layout.control_center.bottom) * 0.5;
                let pill_w = s(13.0, dpi);
                let pill_h = s(4.8, dpi);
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
                    canvas.rt.DrawRoundedRectangle(&top_pill, &fg_brush, 1.2 * dpi, None);
                    canvas.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F {
                                x: top_pill.rect.right - pill_h * 0.5,
                                y: (top_pill.rect.top + top_pill.rect.bottom) * 0.5,
                            },
                            radiusX: pill_h * 0.45,
                            radiusY: pill_h * 0.45,
                        },
                        &accent_brush,
                    );
                    canvas.rt.DrawRoundedRectangle(&bot_pill, &fg_brush, 1.2 * dpi, None);
                    canvas.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F {
                                x: bot_pill.rect.left + pill_h * 0.5,
                                y: (bot_pill.rect.top + bot_pill.rect.bottom) * 0.5,
                            },
                            radiusX: pill_h * 0.45,
                            radiusY: pill_h * 0.45,
                        },
                        &fg_brush,
                    );
                }

                // 13: Live Clock
                draw_hover(13, layout.clock);
                canvas.draw_text(
                    &st.snapshot.clock_text,
                    &clock_fmt,
                    D2D_RECT_F {
                        left: layout.clock.left,
                        top: layout.clock.top,
                        right: layout.clock.right - s(6.0, dpi),
                        bottom: layout.clock.bottom,
                    },
                    &fg_brush,
                );
            }

            canvas.end_draw_to_hdc(hdc);
        }
    }

    unsafe {
        let _ = EndPaint(hwnd, &ps);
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
        WM_PAINT => {
            paint_menubar(hwnd, st);
            LRESULT(0)
        }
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
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
            LRESULT(0)
        }
        WM_MENUBAR_UPDATE => {
            let cfg_ptr = lparam.0 as *mut GlassConfig;
            if !cfg_ptr.is_null() {
                let new_cfg = *Box::from_raw(cfg_ptr);
                st.config = new_cfg;
                let mut bar_cfg = st.config;
                bar_cfg.blur_sigma = st.config.menubar_blur;
                apply_overlay_acrylic(hwnd, &bar_cfg, 0.78, false);
                if let Some(cc) = &st.control_center {
                    cc.update(st.config, st.snapshot.clone());
                }
                let _ = InvalidateRect(hwnd, None, false);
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
                }
            }
            LRESULT(0)
        }
        WM_MENUBAR_STOP => {
            if let Some(cc) = &st.control_center {
                cc.hide();
            }
            unregister_top_appbar(hwnd, st);
            let _ = KillTimer(hwnd, TIMER_REFRESH);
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
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let layout = compute_layout(st, (rc.right - rc.left) as f32, (rc.bottom - rc.top) as f32);

            let mut idx = -1;
            if hit(&layout.logo, x, y) {
                idx = 0;
            } else if hit(&layout.app_name, x, y) {
                idx = 1;
            } else if hit(&layout.menus[0], x, y) {
                idx = 2;
            } else if hit(&layout.menus[1], x, y) {
                idx = 3;
            } else if hit(&layout.menus[2], x, y) {
                idx = 4;
            } else if hit(&layout.menus[3], x, y) {
                idx = 5;
            } else if layout.overflow_btn.as_ref().is_some_and(|r| hit(r, x, y)) {
                idx = 19;
            } else if let Some(slot) = layout.tray_slots.iter().find(|s| hit(&s.rect, x, y)) {
                idx = slot.id;
            } else if layout.battery.as_ref().is_some_and(|r| hit(r, x, y)) {
                idx = 11;
            } else if hit(&layout.control_center, x, y) {
                idx = 12;
            } else if hit(&layout.clock, x, y) {
                idx = 13;
            }

            if idx != st.hover_item {
                st.hover_item = idx;
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            if st.hover_item != -1 {
                st.hover_item = -1;
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let layout = compute_layout(st, (rc.right - rc.left) as f32, (rc.bottom - rc.top) as f32);
            let anchor_y = st.bar_h;

            if hit(&layout.logo, x, y) || hit(&layout.app_name, x, y) {
                show_tahoe_system_menu(hwnd, st, layout.logo.left as i32, anchor_y);
            } else if hit(&layout.menus[0], x, y) {
                show_dropdown_menu(hwnd, 0, layout.menus[0].left as i32, anchor_y);
            } else if hit(&layout.menus[1], x, y) {
                show_dropdown_menu(hwnd, 1, layout.menus[1].left as i32, anchor_y);
            } else if hit(&layout.menus[2], x, y) {
                show_dropdown_menu(hwnd, 2, layout.menus[2].left as i32, anchor_y);
            } else if hit(&layout.menus[3], x, y) {
                show_dropdown_menu(hwnd, 3, layout.menus[3].left as i32, anchor_y);
            } else if layout.overflow_btn.as_ref().is_some_and(|r| hit(r, x, y)) {
                st.overflow_expanded = !st.overflow_expanded;
                let _ = InvalidateRect(hwnd, None, false);
            } else if let Some(slot) = layout.tray_slots.iter().find(|s| hit(&s.rect, x, y)) {
                match slot.bit {
                    TRAY_BIT_GLASSFORGE => dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0),
                    TRAY_BIT_WIFI => open_shell_target("ms-settings:network-wifi"),
                    TRAY_BIT_VOLUME => open_shell_target("ms-settings:sound"),
                    TRAY_BIT_SECURITY => open_shell_target("windowsdefender:"),
                    TRAY_BIT_ONEDRIVE => open_shell_target("ms-settings:sync"),
                    TRAY_BIT_BLUETOOTH => open_shell_target("ms-settings:bluetooth"),
                    _ => {}
                }
            } else if layout.battery.as_ref().is_some_and(|r| hit(r, x, y)) {
                open_shell_target("ms-settings:powersleep");
            } else if hit(&layout.control_center, x, y) {
                if let Some(cc) = &st.control_center {
                    cc.toggle(st.screen_w, st.bar_h);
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
