use std::ffi::c_void;
use std::fs;
use std::mem::size_of;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use windows::core::w;
use windows::Win32::Foundation::{BOOL, CloseHandle, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::{GetCurrentProcess, GetCurrentProcessId};
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::Shell::{
    SHAppBarMessage, ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, FindWindowW, GetAncestor, GetClassNameW, GetForegroundWindow,
    GetGUIThreadInfo, GetSystemMetrics, GetWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    IsZoomed, SetWindowPos, ShowWindow, SystemParametersInfoW, GA_ROOT, GUITHREADINFO,
    GUI_INMENUMODE, GUI_POPUPMENUMODE, GWL_EXSTYLE, GWL_STYLE, GW_OWNER, HWND_TOPMOST,
    SM_CXSCREEN, SM_CYSCREEN, SPIF_SENDCHANGE, SPI_GETWORKAREA, SPI_SETWORKAREA, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_MAXIMIZE,
    SW_RESTORE, SW_SHOW, WS_CAPTION, WS_CHILD, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
    WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
    WS_THICKFRAME,
};

use crate::dwm::is_window_cloaked;

#[derive(Debug, Clone, Copy)]
pub struct PrimaryMonitorInfo {
    pub full_rect: RECT,
    pub work_rect: RECT,
    pub width: i32,
    pub height: i32,
    pub dpi_scale: f32,
}

pub fn get_primary_monitor_info() -> PrimaryMonitorInfo {
    unsafe {
        let pt = windows::Win32::Foundation::POINT { x: 0, y: 0 };
        let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTOPRIMARY);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            let dpi = GetDpiForSystem().max(96);
            PrimaryMonitorInfo {
                full_rect: mi.rcMonitor,
                work_rect: mi.rcWork,
                width: mi.rcMonitor.right - mi.rcMonitor.left,
                height: mi.rcMonitor.bottom - mi.rcMonitor.top,
                dpi_scale: dpi as f32 / 96.0,
            }
        } else {
            let w = GetSystemMetrics(SM_CXSCREEN).max(1280);
            let h = GetSystemMetrics(SM_CYSCREEN).max(720);
            PrimaryMonitorInfo {
                full_rect: RECT {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: h,
                },
                work_rect: RECT {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: h - 48,
                },
                width: w,
                height: h,
                dpi_scale: 1.0,
            }
        }
    }
}

pub fn get_work_area() -> RECT {
    let mut rc = RECT::default();
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&mut rc as *mut RECT).cast::<c_void>()),
            windows::Win32::UI::WindowsAndMessaging::SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    rc
}

pub fn set_work_area(mut rect: RECT) {
    unsafe {
        // SPIF_SENDCHANGE already broadcasts WM_SETTINGCHANGE once to top-level windows
        let _ = SystemParametersInfoW(
            SPI_SETWORKAREA,
            0,
            Some((&mut rect as *mut RECT).cast::<c_void>()),
            SPIF_SENDCHANGE,
        );
    }
}

/// Finds the primary taskbar (`Shell_TrayWnd`) and every secondary monitor taskbar (`Shell_SecondaryTrayWnd`).
pub fn find_all_taskbar_windows() -> Vec<HWND> {
    let mut out = Vec::new();
    unsafe {
        if let Ok(primary) = FindWindowW(w!("Shell_TrayWnd"), None) {
            if !primary.is_invalid() {
                out.push(primary);
            }
        }
        let mut prev = HWND::default();
        loop {
            match FindWindowExW(HWND::default(), prev, w!("Shell_SecondaryTrayWnd"), None) {
                Ok(hwnd) if !hwnd.is_invalid() => {
                    out.push(hwnd);
                    prev = hwnd;
                }
                _ => break,
            }
        }
    }
    out
}

pub fn get_window_class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) };
    if len <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

pub fn get_window_title(hwnd: HWND) -> String {
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    let copied = unsafe { GetWindowTextW(hwnd, &mut buf) };
    if copied <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buf[..copied as usize])
    }
}

/// Returns true if `class` identifies a Windows desktop, taskbar, context menu, XAML/WinUI
/// popup host, shadow, tooltip, IME, or GlassForge overlay window that must NEVER receive
/// DWM window styling, work-area repositioning, or Dock app tracking.
pub fn is_excluded_window_class(class: &str) -> bool {
    if class.is_empty() {
        return true;
    }
    if matches!(
        class,
        "Progman"
            | "WorkerW"
            | "SHELLDLL_DefView"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Shell_LightDismissOverlay"
            | "Shell_InputSwitchTopLevelWindow"
            | "Shell_InputSwitchDismissOverlay"
            | "Windows.UI.Core.CoreWindow"
            | "ApplicationManager_DesktopShellWindow"
            | "EdgeUiInputTopWndClass"
            | "ForegroundStaging"
            | "MultitaskingViewFrame"
            | "TaskListThumbnailWnd"
            | "TaskListOverlayWnd"
            | "NotifyIconOverflowWindow"
            | "TopLevelWindowForOverflowXamlIsland"
            | "XamlExplorerHostIslandWindow"
            | "Xaml_WindowedPopupClass"
            | "PopupHost"
            | "DesktopWindowXamlSource"
            | "Windows.UI.Composition.DesktopWindowContentBridge"
            | "Windows.UI.Input.InputSite.WindowClass"
            | "Microsoft.UI.Content.PopupWindowSiteBridge"
            | "Microsoft.UI.Content.DesktopChildSiteBridge"
            | "Microsoft.UI.Input.InputSite.WindowClass"
            | "#32768"
            | "#32769"
            | "#32771"
            | "#32772"
            | "SysShadow"
            | "SysDragImage"
            | "DropDown"
            | "ComboLBox"
            | "tooltips_class32"
            | "IME"
            | "MSCTFIME UI"
            | "GlassForgeDockWnd"
            | "GlassForgeDockBackdropWnd"
            | "GlassForgeDockTipWnd"
            | "GlassForgeDockMenuWnd"
            | "GlassForgeStackWnd"
            | "GlassForgeLaunchpadWnd"
            | "GlassForgeStageManagerWnd"
            | "GlassForgeMissionControlWnd"
            | "GlassForgeAppSwitcherWnd"
            | "GlassForgeMenuBarWnd"
            | "GlassForgeMenuPopupWnd"
            | "GlassForgeControlCenterWnd"
            | "GlassForgeNotificationWnd"
            | "GlassForgeAboutMacWnd"
            | "GlassForgeSpotlightWnd"
            | "GlassForgeGenieAnimWnd"
    ) {
        return true;
    }
    class.starts_with("Xaml_")
        || class.starts_with("Microsoft.UI.Content.")
        || class.starts_with("Windows.UI.")
        || class.starts_with("Shell_")
        || class.contains("Popup")
        || class.contains("XamlIsland")
        || class.contains("XamlSource")
        || class.contains("Tooltip")
        || class.contains("ToolTip")
}

/// Returns true if a window title belongs to an internal Windows shell popup or input host
/// (such as Windows 11's `Xaml_WindowedPopupClass` desktop context menu titled `"PopupHost"`).
pub fn is_excluded_window_title(title: &str) -> bool {
    let t = title.trim();
    t.is_empty()
        || matches!(
            t,
            "PopupHost"
                | "Program Manager"
                | "Windows Input Experience"
                | "DesktopWindowXamlSource"
                | "Microsoft Text Input Application"
        )
}

/// Structural Win32 style/ownership classifier that rejects context menus, XAML/WinUI popups,
/// shadows, tooltips, flyouts, light-dismiss backdrops, and owned transient windows while
/// preserving normal top-level user application windows.
pub fn has_popup_or_overlay_styles(style: u32, ex_style: u32, has_owner: bool) -> bool {
    if (style & WS_CHILD.0) != 0 {
        return true;
    }
    if (ex_style & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0 | WS_EX_TRANSPARENT.0)) != 0 {
        return true;
    }
    let has_caption = (style & WS_CAPTION.0) == WS_CAPTION.0;
    let has_thickframe = (style & WS_THICKFRAME.0) != 0;
    let is_popup = (style & WS_POPUP.0) != 0;
    let is_app_window = (ex_style & WS_EX_APPWINDOW.0) != 0;
    let is_noredirection = (ex_style & WS_EX_NOREDIRECTIONBITMAP.0) != 0;

    // Context menus (#32768, Xaml_WindowedPopupClass, Chrome/Electron menus), flyouts,
    // shadows, and shell overlays are WS_POPUP without a full WS_CAPTION frame.
    if is_popup && !has_caption {
        return true;
    }
    // DirectComposition / XAML popup surfaces without a caption frame must never be touched
    // by DwmSetWindowAttribute or SetWindowPos.
    if is_noredirection && !has_caption {
        return true;
    }
    // Owned transient popups / submenus / flyouts without WS_EX_APPWINDOW
    if has_owner && !is_app_window {
        return true;
    }
    // Frameless non-app overlays
    if !has_caption && !has_thickframe && !is_app_window {
        return true;
    }
    false
}

/// Returns true if a classic Win32 menu (`#32768`) or Windows 11 modern XAML desktop context menu
/// (`Xaml_WindowedPopupClass`, `Microsoft.UI.Content.PopupWindowSiteBridge`, etc.) is currently
/// open so periodic shell watchdogs never disturb or dismiss an active right-click menu.
pub fn is_popup_menu_active() -> bool {
    unsafe {
        let mut gti = GUITHREADINFO {
            cbSize: size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(0, &mut gti).is_ok()
            && (gti.flags.0 & (GUI_INMENUMODE.0 | GUI_POPUPMENUMODE.0)) != 0
        {
            return true;
        }

        let fg = GetForegroundWindow();
        if !fg.is_invalid() && IsWindowVisible(fg).as_bool() {
            let cls = get_window_class_name(fg);
            if matches!(
                cls.as_str(),
                "#32768"
                    | "Xaml_WindowedPopupClass"
                    | "XamlExplorerHostIslandWindow"
                    | "PopupHost"
                    | "Shell_LightDismissOverlay"
                    | "Microsoft.UI.Content.PopupWindowSiteBridge"
            ) || cls.starts_with("Xaml_")
                || cls.contains("Popup")
            {
                return true;
            }
            let style = GetWindowLongPtrW(fg, GWL_STYLE) as u32;
            if (style & WS_POPUP.0) != 0 && (style & WS_CAPTION.0) != WS_CAPTION.0 {
                return true;
            }
        }

        // Fast check across all instances of Win32 / XAML popup menu classes (Explorer often
        // keeps pooled invisible Xaml_WindowedPopupClass instances alongside the visible one).
        for class_w in [
            w!("#32768"),
            w!("Xaml_WindowedPopupClass"),
            w!("Microsoft.UI.Content.PopupWindowSiteBridge"),
        ] {
            let mut prev = HWND::default();
            loop {
                match FindWindowExW(HWND::default(), prev, class_w, None) {
                    Ok(h) if !h.is_invalid() => {
                        if IsWindowVisible(h).as_bool() {
                            return true;
                        }
                        prev = h;
                    }
                    _ => break,
                }
            }
        }
    }
    false
}

/// Returns true if `hwnd` is a normal visible user application window suitable for
/// DWM Liquid Glass styling or Dock tracking.
pub fn is_normal_app_window(hwnd: HWND, allow_minimized: bool) -> bool {
    if hwnd.is_invalid() {
        return false;
    }
    unsafe {
        // Never send cross-thread WM_GETTEXTLENGTH to our own process's windows
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 || pid == GetCurrentProcessId() {
            return false;
        }
        if !IsWindowVisible(hwnd).as_bool() {
            return false;
        }
        let iconic = IsIconic(hwnd).as_bool();
        if !allow_minimized && iconic {
            return false;
        }
        if GetAncestor(hwnd, GA_ROOT) != hwnd {
            return false;
        }
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let has_owner = GetWindow(hwnd, GW_OWNER)
            .map(|o| !o.is_invalid())
            .unwrap_or(false);
        if has_popup_or_overlay_styles(style, ex_style, has_owner) {
            return false;
        }
        if is_window_cloaked(hwnd) {
            return false;
        }
        let class = get_window_class_name(hwnd);
        if is_excluded_window_class(&class) {
            return false;
        }
        if GetWindowTextLengthW(hwnd) <= 0 {
            return false;
        }
        let title = get_window_title(hwnd);
        if is_excluded_window_title(&title) {
            return false;
        }

        // Skip zero-sized / tiny transient staging windows and fullscreen exclusive windows
        if !iconic {
            let mut rc = RECT::default();
            if GetWindowRect(hwnd, &mut rc).is_ok() {
                let w = rc.right - rc.left;
                let h = rc.bottom - rc.top;
                if w < 100 || h < 60 {
                    return false;
                }
                if !allow_minimized {
                    let mon = get_primary_monitor_info();
                    let covers_full = rc.left <= mon.full_rect.left
                        && rc.top <= mon.full_rect.top
                        && rc.right >= mon.full_rect.right
                        && rc.bottom >= mon.full_rect.bottom
                        && (style & WS_CAPTION.0) != WS_CAPTION.0;
                    if covers_full {
                        return false;
                    }
                }
            }
        }

        true
    }
}

/// Finds the first running Windows PID matching an executable name (case-insensitive, e.g. `"dwm.exe"`).
pub fn find_process_pid(target_exe: &str) -> u32 {
    let want = target_exe.to_ascii_lowercase();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return 0;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut found = 0u32;
        if Process32FirstW(snap, &mut entry).is_ok() {
            loop {
                let end = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..end]).to_ascii_lowercase();
                if name == want {
                    found = entry.th32ProcessID;
                    break;
                }
                if Process32NextW(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
        found
    }
}

/// Returns the current process's working set memory in MiB.
pub fn get_current_process_memory_mb() -> f64 {
    unsafe {
        let mut pmc = PROCESS_MEMORY_COUNTERS::default();
        if K32GetProcessMemoryInfo(
            GetCurrentProcess(),
            &mut pmc,
            std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        )
        .as_bool()
        {
            ((pmc.WorkingSetSize as f64) / (1024.0 * 1024.0) * 10.0).round() / 10.0
        } else {
            14.2
        }
    }
}

/// Logical 28px macOS Tahoe 26 Menu Bar height scaled to the active primary monitor DPI.
pub fn compute_tahoe_menubar_height(dpi_scale: f32) -> i32 {
    (28.0 * dpi_scale.clamp(1.0, 2.5)).round() as i32
}

/// Computes the exact Tahoe desktop work area:
/// - Reserves the top strip (`bar_h`) when the Tahoe Menu Bar is enabled so NO open or
///   maximized window is ever covered by the top bar.
/// - Extends ALL the way down to `mon.full_rect.bottom` (and full left..right) with ZERO
///   dead empty strip around the floating Tahoe Dock.
pub fn compute_tahoe_work_area(enable_menubar: bool) -> RECT {
    let mon = get_primary_monitor_info();
    let top_pad = if enable_menubar {
        compute_tahoe_menubar_height(mon.dpi_scale)
    } else {
        0
    };
    RECT {
        left: mon.full_rect.left,
        top: mon.full_rect.top + top_pad,
        right: mon.full_rect.right,
        bottom: mon.full_rect.bottom,
    }
}

/// Queries Windows Explorer's taskbar AppBar state (`ABS_AUTOHIDE` bit etc.).
pub fn get_taskbar_appbar_state() -> usize {
    unsafe {
        let mut abd = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            ..Default::default()
        };
        SHAppBarMessage(ABM_GETSTATE, &mut abd)
    }
}

/// Sets Windows Explorer's taskbar AppBar state (e.g. `ABS_AUTOHIDE as usize` so Explorer
/// releases its 48px bottom work-area strip cleanly, or `0` to restore always-visible taskbar).
pub fn set_taskbar_appbar_state(state: usize) {
    unsafe {
        let tray = FindWindowW(w!("Shell_TrayWnd"), None).unwrap_or_default();
        let mut abd = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: tray,
            lParam: LPARAM(state as isize),
            ..Default::default()
        };
        let _ = SHAppBarMessage(ABM_SETSTATE, &mut abd);
    }
}

pub fn set_taskbar_autohide_state(enable_autohide: bool) {
    let flags = if enable_autohide {
        ABS_AUTOHIDE as usize
    } else {
        0usize
    };
    set_taskbar_appbar_state(flags);
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ShellBackup {
    taskbar_state: usize,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

fn shell_backup_path() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        PathBuf::from(appdata)
            .join("GlassForge")
            .join("shell_backup.json")
    } else {
        PathBuf::from("glassforge_shell_backup.json")
    }
}

/// Persists original taskbar AppBar state + work area on first apply so even `--restore`
/// after a forced crash can bring back the exact pre-GlassForge desktop geometry.
pub fn save_shell_backup_if_missing(taskbar_state: usize, work: RECT) {
    let path = shell_backup_path();
    if path.exists() {
        return;
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let backup = ShellBackup {
        taskbar_state,
        left: work.left,
        top: work.top,
        right: work.right,
        bottom: work.bottom,
    };
    if let Ok(json) = serde_json::to_string_pretty(&backup) {
        let _ = fs::write(path, json);
    }
}

/// Reads and deletes the persisted pre-GlassForge shell backup if present.
pub fn take_shell_backup() -> Option<(usize, RECT)> {
    let path = shell_backup_path();
    let raw = fs::read_to_string(&path).ok()?;
    let _ = fs::remove_file(&path);
    let b: ShellBackup = serde_json::from_str(&raw).ok()?;
    Some((
        b.taskbar_state,
        RECT {
            left: b.left,
            top: b.top,
            right: b.right,
            bottom: b.bottom,
        },
    ))
}

/// Bulletproof native Windows 11 taskbar + work area restore (safe to invoke from `--restore`,
/// panic hook, or clean exit).
pub fn restore_native_windows_shell_fallback() {
    let backup = take_shell_backup();
    let orig_state = backup.map(|(s, _)| s).unwrap_or(0);
    set_taskbar_appbar_state(orig_state);

    let mut tray_h = 0i32;
    for hwnd in find_all_taskbar_windows() {
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_SHOWWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            if tray_h == 0 {
                let mut rc = RECT::default();
                if GetWindowRect(hwnd, &mut rc).is_ok() {
                    let h = rc.bottom - rc.top;
                    if h > 20 && h < 160 {
                        tray_h = h;
                    }
                }
            }
        }
    }

    let mon = get_primary_monitor_info();
    let target_work = if let Some((_, rc)) = backup {
        if rc.right > rc.left && rc.bottom > rc.top {
            rc
        } else {
            RECT {
                left: mon.full_rect.left,
                top: mon.full_rect.top,
                right: mon.full_rect.right,
                bottom: if orig_state == 0 {
                    mon.full_rect.bottom - tray_h.max((48.0 * mon.dpi_scale).round() as i32)
                } else {
                    mon.full_rect.bottom
                },
            }
        }
    } else {
        RECT {
            left: mon.full_rect.left,
            top: mon.full_rect.top,
            right: mon.full_rect.right,
            bottom: if orig_state == 0 {
                mon.full_rect.bottom - tray_h.max((48.0 * mon.dpi_scale).round() as i32)
            } else {
                mon.full_rect.bottom
            },
        }
    };
    set_work_area(target_work);
}

/// Returns extended visual bounds (without invisible Win11 DWM shadow margins), falling back to
/// `GetWindowRect`.
pub fn get_visible_window_rect(hwnd: HWND) -> Option<RECT> {
    unsafe {
        let mut ext = RECT::default();
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut ext as *mut RECT).cast(),
            size_of::<RECT>() as u32,
        )
        .is_ok()
            && ext.right > ext.left
            && ext.bottom > ext.top
        {
            return Some(ext);
        }
        let mut rc = RECT::default();
        if GetWindowRect(hwnd, &mut rc).is_ok() && rc.right > rc.left && rc.bottom > rc.top {
            Some(rc)
        } else {
            None
        }
    }
}

/// Ensures a visible top-level application window sits strictly below the Tahoe Menu Bar and
/// utilizes the full space below it down to `work.bottom` without clipping or leaving an empty
/// bottom strip. Never touches desktop context menus, XAML/WinUI popups, topmost overlays,
/// owned transient windows, or zero-sized/tiny staging windows.
pub fn fit_window_to_work_area(hwnd: HWND, work: RECT, include_own_process: bool) {
    if hwnd.is_invalid() {
        return;
    }
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let is_own = pid == GetCurrentProcessId();
        if pid == 0 || (!include_own_process && is_own) {
            return;
        }
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return;
        }
        if GetAncestor(hwnd, GA_ROOT) != hwnd {
            return;
        }
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let has_owner = GetWindow(hwnd, GW_OWNER)
            .map(|o| !o.is_invalid())
            .unwrap_or(false);
        if has_popup_or_overlay_styles(style, ex_style, has_owner) {
            return;
        }
        // Never reposition topmost overlays, context menus, flyouts, or PiP windows
        if (ex_style & WS_EX_TOPMOST.0) != 0 {
            return;
        }
        if is_window_cloaked(hwnd) {
            return;
        }

        let class = get_window_class_name(hwnd);
        if is_excluded_window_class(&class) {
            return;
        }
        // Check window title for external windows (skip cross-thread WM_GETTEXT on own process)
        if !is_own {
            if GetWindowTextLengthW(hwnd) <= 0 {
                return;
            }
            let title = get_window_title(hwnd);
            if is_excluded_window_title(&title) {
                return;
            }
        }

        let mut rc = RECT::default();
        if GetWindowRect(hwnd, &mut rc).is_err() {
            return;
        }
        let cur_w = rc.right - rc.left;
        let cur_h = rc.bottom - rc.top;
        // Never touch zero-sized, initializing, or tiny windows
        if cur_w < 160 || cur_h < 100 {
            return;
        }
        let ext = get_visible_window_rect(hwnd).unwrap_or(rc);
        let vis_w = ext.right - ext.left;
        let vis_h = ext.bottom - ext.top;
        if vis_w < 160 || vis_h < 100 {
            return;
        }
        let mon = get_primary_monitor_info();

        // Only adjust windows whose center resides on the primary monitor
        let cx = (ext.left + ext.right) / 2;
        let cy = (ext.top + ext.bottom) / 2;
        if cx < mon.full_rect.left
            || cx > mon.full_rect.right
            || cy < mon.full_rect.top
            || cy > mon.full_rect.bottom
        {
            return;
        }

        // Leave borderless fullscreen games / videos untouched
        let is_borderless_fullscreen = ext.left <= mon.full_rect.left
            && ext.top <= mon.full_rect.top
            && ext.right >= mon.full_rect.right
            && ext.bottom >= mon.full_rect.bottom
            && (style & WS_CAPTION.0) != WS_CAPTION.0;
        if is_borderless_fullscreen {
            return;
        }

        if IsZoomed(hwnd).as_bool() {
            // Re-maximize only if overlapping the Menu Bar or leaving an empty strip at the bottom
            let overlaps_top = ext.top < work.top - 2;
            let leaves_bottom_strip = (work.bottom - ext.bottom).abs() > 10;
            if overlaps_top || leaves_bottom_strip {
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = ShowWindow(hwnd, SW_MAXIMIZE);
            }
            return;
        }

        let top_inset = (ext.top - rc.top).max(0);
        let bottom_inset = (rc.bottom - ext.bottom).max(0);
        let work_h = (work.bottom - work.top).max(200);
        let resizable = (style & WS_THICKFRAME.0) != 0;

        let overlaps_top = ext.top < work.top;
        let snapped_too_tall = ext.top <= work.top + 8 && ext.bottom > work.bottom + 8;

        if overlaps_top || snapped_too_tall {
            let new_vis_top = work.top;
            let new_win_top = new_vis_top - top_inset;
            let mut new_win_h = cur_h;
            if resizable && (new_vis_top + vis_h > work.bottom) {
                let clamped_vis_h = (work.bottom - new_vis_top).min(work_h).max(200);
                new_win_h = clamped_vis_h + top_inset + bottom_inset;
            }
            let _ = SetWindowPos(
                hwnd,
                None,
                rc.left,
                new_win_top,
                cur_w,
                new_win_h,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            );
        }
    }
}

unsafe extern "system" fn enum_fit_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let work = *(lparam.0 as *const RECT);
    fit_window_to_work_area(hwnd, work, true);
    BOOL(1)
}

/// Adjusts every currently open top-level window on the primary monitor so it fits cleanly
/// below the Tahoe Menu Bar and extends all the way down with no bottom empty strip.
pub fn fit_all_open_windows_to_work_area(work: RECT) {
    unsafe {
        let _ = EnumWindows(
            Some(enum_fit_windows_proc),
            LPARAM((&work as *const RECT) as isize),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::{HINSTANCE, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, UnregisterClassW,
        WINDOW_EX_STYLE, WNDCLASSW, WS_CLIPCHILDREN, WS_CLIPSIBLINGS, WS_OVERLAPPEDWINDOW,
        WS_VISIBLE,
    };

    #[test]
    fn excludes_desktop_context_menus_and_shell_overlays_by_class() {
        for cls in [
            "",
            "Progman",
            "WorkerW",
            "SHELLDLL_DefView",
            "Shell_TrayWnd",
            "Shell_SecondaryTrayWnd",
            "Shell_LightDismissOverlay",
            "Shell_InputSwitchTopLevelWindow",
            "Xaml_WindowedPopupClass",
            "XamlExplorerHostIslandWindow",
            "PopupHost",
            "DesktopWindowXamlSource",
            "Windows.UI.Core.CoreWindow",
            "Windows.UI.Composition.DesktopWindowContentBridge",
            "Windows.UI.Input.InputSite.WindowClass",
            "Microsoft.UI.Content.PopupWindowSiteBridge",
            "Microsoft.UI.Content.DesktopChildSiteBridge",
            "#32768",
            "#32769",
            "#32771",
            "#32772",
            "SysShadow",
            "SysDragImage",
            "DropDown",
            "ComboLBox",
            "tooltips_class32",
            "IME",
            "MSCTFIME UI",
            "TopLevelWindowForOverflowXamlIsland",
            "GlassForgeDockWnd",
            "GlassForgeMenuBarWnd",
        ] {
            assert!(
                is_excluded_window_class(cls),
                "expected class `{cls}` to be excluded"
            );
        }

        for app_cls in [
            "CabinetWClass",
            "Chrome_WidgetWin_1",
            "MozillaWindowClass",
            "CASCADIA_HOSTING_WINDOW_CLASS",
            "Notepad",
            "ApplicationFrameWindow",
            "WinUIDesktopWin32WindowClass",
            "ConsoleWindowClass",
            "TaskManagerWindow",
            "OpusApp",
            "XLMAIN",
            "MSPaintApp",
        ] {
            assert!(
                !is_excluded_window_class(app_cls),
                "expected normal app class `{app_cls}` NOT to be excluded"
            );
        }
    }

    #[test]
    fn excludes_popup_host_and_empty_titles() {
        for title in [
            "",
            "   ",
            "PopupHost",
            "Program Manager",
            "Windows Input Experience",
            "DesktopWindowXamlSource",
            "Microsoft Text Input Application",
        ] {
            assert!(
                is_excluded_window_title(title),
                "expected title `{title}` to be excluded"
            );
        }

        for app_title in [
            "Visual Studio Code",
            "File Explorer",
            "Untitled - Notepad",
            "GlassForge",
        ] {
            assert!(
                !is_excluded_window_title(app_title),
                "expected normal app title `{app_title}` NOT to be excluded"
            );
        }
    }

    #[test]
    fn rejects_popup_and_overlay_win32_styles_while_accepting_normal_apps() {
        let win11_xaml_menu_style =
            WS_POPUP.0 | WS_VISIBLE.0 | WS_CLIPSIBLINGS.0 | WS_CLIPCHILDREN.0;
        let win11_xaml_menu_ex = WS_EX_TOPMOST.0 | WS_EX_NOREDIRECTIONBITMAP.0;
        assert!(has_popup_or_overlay_styles(
            win11_xaml_menu_style,
            win11_xaml_menu_ex,
            true
        ));
        assert!(has_popup_or_overlay_styles(
            win11_xaml_menu_style,
            win11_xaml_menu_ex,
            false
        ));

        // Classic Win32 #32768 context menu
        assert!(has_popup_or_overlay_styles(
            WS_POPUP.0 | WS_VISIBLE.0,
            WS_EX_TOPMOST.0,
            false
        ));

        // Chrome / Electron context menu popup
        assert!(has_popup_or_overlay_styles(
            WS_POPUP.0 | WS_VISIBLE.0,
            WS_EX_TOPMOST.0 | WS_EX_NOACTIVATE.0,
            true
        ));

        // Frameless DirectComposition overlay without caption
        assert!(has_popup_or_overlay_styles(
            WS_VISIBLE.0,
            WS_EX_NOREDIRECTIONBITMAP.0,
            false
        ));

        // Tool window / click-through / child / owned without WS_EX_APPWINDOW
        assert!(has_popup_or_overlay_styles(
            WS_OVERLAPPEDWINDOW.0 | WS_VISIBLE.0,
            WS_EX_TOOLWINDOW.0,
            false
        ));
        assert!(has_popup_or_overlay_styles(
            WS_OVERLAPPEDWINDOW.0 | WS_VISIBLE.0,
            WS_EX_TRANSPARENT.0,
            false
        ));
        assert!(has_popup_or_overlay_styles(
            WS_CHILD.0 | WS_VISIBLE.0,
            0,
            false
        ));
        assert!(has_popup_or_overlay_styles(
            WS_OVERLAPPEDWINDOW.0 | WS_VISIBLE.0,
            0,
            true
        ));

        // Normal Win32 / Chromium / Terminal / Explorer / UWP app windows
        assert!(!has_popup_or_overlay_styles(
            WS_OVERLAPPEDWINDOW.0 | WS_VISIBLE.0,
            0,
            false
        ));
        assert!(!has_popup_or_overlay_styles(
            WS_OVERLAPPEDWINDOW.0 | WS_VISIBLE.0,
            WS_EX_NOREDIRECTIONBITMAP.0,
            false
        ));
        assert!(!has_popup_or_overlay_styles(
            WS_OVERLAPPEDWINDOW.0 | WS_VISIBLE.0,
            WS_EX_APPWINDOW.0,
            true
        ));
    }

    unsafe extern "system" fn test_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    #[test]
    fn fit_window_to_work_area_ignores_real_win32_popups_and_fits_normal_apps() {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).unwrap().into();
            let cls_name = w!("GlassForgeTestWndClass");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(test_wnd_proc),
                hInstance: hinst,
                lpszClassName: cls_name,
                ..Default::default()
            };
            let atom = RegisterClassW(&wc);
            assert_ne!(atom, 0, "RegisterClassW failed");

            let mon = get_primary_monitor_info();
            let work = RECT {
                left: mon.full_rect.left,
                top: mon.full_rect.top + 36,
                right: mon.full_rect.right,
                bottom: mon.full_rect.bottom,
            };

            // 1. Simulated zero-sized newly created desktop right-click popup at (0, 0, 0, 0)
            let zero_popup = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_NOREDIRECTIONBITMAP,
                cls_name,
                w!("PopupHost"),
                WS_POPUP | WS_VISIBLE | WS_CLIPSIBLINGS | WS_CLIPCHILDREN,
                0,
                0,
                0,
                0,
                None,
                None,
                hinst,
                None,
            )
            .expect("create zero popup");
            let mut before_zero = RECT::default();
            let _ = GetWindowRect(zero_popup, &mut before_zero);
            fit_window_to_work_area(zero_popup, work, true);
            let mut after_zero = RECT::default();
            let _ = GetWindowRect(zero_popup, &mut after_zero);
            assert_eq!(
                (before_zero.left, before_zero.top, before_zero.right, before_zero.bottom),
                (after_zero.left, after_zero.top, after_zero.right, after_zero.bottom),
                "zero-sized popup must NEVER be moved or resized"
            );

            // 2. Simulated right-click context menu overlapping the top edge
            let menu_popup = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_NOREDIRECTIONBITMAP,
                cls_name,
                w!("PopupHost"),
                WS_POPUP | WS_VISIBLE,
                mon.full_rect.left + 120,
                mon.full_rect.top + 8,
                260,
                380,
                None,
                None,
                hinst,
                None,
            )
            .expect("create menu popup");
            let mut before_menu = RECT::default();
            let _ = GetWindowRect(menu_popup, &mut before_menu);
            fit_window_to_work_area(menu_popup, work, true);
            let mut after_menu = RECT::default();
            let _ = GetWindowRect(menu_popup, &mut after_menu);
            assert_eq!(
                (before_menu.left, before_menu.top, before_menu.right, before_menu.bottom),
                (after_menu.left, after_menu.top, after_menu.right, after_menu.bottom),
                "desktop right-click popup menu must NEVER be moved by fit_window_to_work_area"
            );

            // 3. Normal overlapped application window overlapping the top Menu Bar SHOULD fit below work.top
            let normal_app = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                cls_name,
                w!("Normal App Window"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                mon.full_rect.left + 100,
                mon.full_rect.top,
                640,
                420,
                None,
                None,
                hinst,
                None,
            )
            .expect("create normal app");
            fit_window_to_work_area(normal_app, work, true);
            let ext_after = get_visible_window_rect(normal_app).unwrap();
            assert!(
                ext_after.top >= work.top - 1,
                "normal app window should be fitted below Menu Bar (ext.top={}, work.top={})",
                ext_after.top,
                work.top
            );

            let _ = DestroyWindow(zero_popup);
            let _ = DestroyWindow(menu_popup);
            let _ = DestroyWindow(normal_app);
            let _ = UnregisterClassW(cls_name, hinst);

            // 4. Verify is_popup_menu_active detects a visible Xaml_WindowedPopupClass even when
            //    a hidden pooled instance exists ahead of it in Z-order.
            let xaml_cls = w!("Xaml_WindowedPopupClass");
            let xaml_wc = WNDCLASSW {
                lpfnWndProc: Some(test_wnd_proc),
                hInstance: hinst,
                lpszClassName: xaml_cls,
                ..Default::default()
            };
            let xaml_atom = RegisterClassW(&xaml_wc);
            assert_ne!(xaml_atom, 0, "RegisterClassW(Xaml_WindowedPopupClass) failed");

            let hidden_pool = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_NOREDIRECTIONBITMAP,
                xaml_cls,
                w!("PopupHost"),
                WS_POPUP, // hidden
                0,
                0,
                100,
                100,
                None,
                None,
                hinst,
                None,
            )
            .expect("create hidden pooled popup");
            assert!(
                !is_popup_menu_active(),
                "hidden pooled Xaml_WindowedPopupClass must not trigger is_popup_menu_active"
            );

            let visible_menu = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_NOREDIRECTIONBITMAP,
                xaml_cls,
                w!("PopupHost"),
                WS_POPUP | WS_VISIBLE,
                200,
                200,
                240,
                320,
                None,
                None,
                hinst,
                None,
            )
            .expect("create visible xaml context menu");
            assert!(
                is_popup_menu_active(),
                "visible Xaml_WindowedPopupClass must trigger is_popup_menu_active"
            );

            let _ = DestroyWindow(visible_menu);
            let _ = DestroyWindow(hidden_pool);
            let _ = UnregisterClassW(xaml_cls, hinst);
            assert!(
                !is_popup_menu_active(),
                "after destroying popup menus, is_popup_menu_active must return false"
            );
        }
    }
}
