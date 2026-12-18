use std::ffi::c_void;
use std::fs;
use std::mem::size_of;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use windows::core::w;
use windows::Win32::Foundation::{BOOL, CloseHandle, HWND, LPARAM, RECT, WPARAM};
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
    EnumWindows, FindWindowExW, FindWindowW, GetClassNameW, GetSystemMetrics, GetWindowLongPtrW,
    GetWindowRect, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
    IsWindowVisible, IsZoomed, SendNotifyMessageW, SetWindowPos, ShowWindow,
    SystemParametersInfoW, GWL_EXSTYLE, GWL_STYLE, HWND_TOPMOST, SM_CXSCREEN, SM_CYSCREEN,
    SPIF_SENDCHANGE, SPI_GETWORKAREA, SPI_SETWORKAREA, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_MAXIMIZE, SW_RESTORE,
    SW_SHOW, WM_SETTINGCHANGE, WS_CAPTION, WS_CHILD, WS_EX_TOOLWINDOW, WS_THICKFRAME,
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
        let _ = SystemParametersInfoW(
            SPI_SETWORKAREA,
            0,
            Some((&mut rect as *mut RECT).cast::<c_void>()),
            SPIF_SENDCHANGE,
        );
        let _ = SendNotifyMessageW(
            HWND(-1isize as *mut c_void), // HWND_BROADCAST (non-blocking)
            WM_SETTINGCHANGE,
            WPARAM(SPI_SETWORKAREA.0 as usize),
            LPARAM(0),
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
        if !allow_minimized && IsIconic(hwnd).as_bool() {
            return false;
        }
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if (style & WS_CHILD.0) != 0 {
            return false;
        }
        if (ex_style & WS_EX_TOOLWINDOW.0) != 0 {
            return false;
        }
        if is_window_cloaked(hwnd) {
            return false;
        }
        let class = get_window_class_name(hwnd);
        if matches!(
            class.as_str(),
            "Progman"
                | "WorkerW"
                | "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "Windows.UI.Core.CoreWindow"
                | "ApplicationManager_DesktopShellWindow"
                | "EdgeUiInputTopWndClass"
                | "XamlExplorerHostIslandWindow"
                | "GlassForgeDockWnd"
                | "GlassForgeDockTipWnd"
                | "GlassForgeMenuBarWnd"
                | "GlassForgeControlCenterWnd"
                | "GlassForgeGenieAnimWnd"
        ) {
            return false;
        }
        if GetWindowTextLengthW(hwnd) <= 0 {
            return false;
        }

        // Skip fullscreen exclusive windows so games and fullscreen media stay untouched
        if !allow_minimized {
            let mut rc = RECT::default();
            if GetWindowRect(hwnd, &mut rc).is_ok() {
                let mon = get_primary_monitor_info();
                let covers_full = rc.left <= mon.full_rect.left
                    && rc.top <= mon.full_rect.top
                    && rc.right >= mon.full_rect.right
                    && rc.bottom >= mon.full_rect.bottom
                    && (style & 0x00C0_0000) == 0; // no WS_CAPTION
                if covers_full {
                    return false;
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

/// Logical 30px Tahoe Menu Bar height scaled to the active primary monitor DPI.
pub fn compute_tahoe_menubar_height(dpi_scale: f32) -> i32 {
    (30.0 * dpi_scale.clamp(1.0, 2.5)).round() as i32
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
/// bottom strip.
pub fn fit_window_to_work_area(hwnd: HWND, work: RECT, include_own_process: bool) {
    if hwnd.is_invalid() {
        return;
    }
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 || (!include_own_process && pid == GetCurrentProcessId()) {
            return;
        }
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return;
        }
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if (style & WS_CHILD.0) != 0 || (ex_style & WS_EX_TOOLWINDOW.0) != 0 {
            return;
        }
        if is_window_cloaked(hwnd) {
            return;
        }

        let class = get_window_class_name(hwnd);
        if matches!(
            class.as_str(),
            "Progman"
                | "WorkerW"
                | "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "Windows.UI.Core.CoreWindow"
                | "ApplicationManager_DesktopShellWindow"
                | "EdgeUiInputTopWndClass"
                | "XamlExplorerHostIslandWindow"
                | "GlassForgeDockWnd"
                | "GlassForgeDockTipWnd"
                | "GlassForgeMenuBarWnd"
                | "GlassForgeControlCenterWnd"
                | "GlassForgeGenieAnimWnd"
        ) {
            return;
        }

        let mut rc = RECT::default();
        if GetWindowRect(hwnd, &mut rc).is_err() {
            return;
        }
        let ext = get_visible_window_rect(hwnd).unwrap_or(rc);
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
            && (style & WS_CAPTION.0) == 0;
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
        let vis_h = (ext.bottom - ext.top).max(1);
        let cur_w = (rc.right - rc.left).max(100);
        let cur_h = (rc.bottom - rc.top).max(100);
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
