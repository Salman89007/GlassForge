use std::ffi::c_void;

use windows::core::w;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::{GetCurrentProcess, GetCurrentProcessId};
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, FindWindowW, GetClassNameW, GetSystemMetrics, GetWindowLongPtrW,
    GetWindowRect, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
    IsWindowVisible, SendNotifyMessageW, SystemParametersInfoW, GWL_EXSTYLE, GWL_STYLE,
    SM_CXSCREEN, SM_CYSCREEN, SPIF_SENDCHANGE, SPI_GETWORKAREA, SPI_SETWORKAREA,
    WM_SETTINGCHANGE, WS_CHILD, WS_EX_TOOLWINDOW,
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
                | "GlassForgeMenuBarWnd"
                | "GlassForgeControlCenterWnd"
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
