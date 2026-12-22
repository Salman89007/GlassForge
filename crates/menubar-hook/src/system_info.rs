use std::path::Path;

use glassforge_common::taskbar::{get_window_class_name, is_excluded_window_class};
use windows::core::PWSTR;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Networking::WinInet::{InternetGetConnectedState, INTERNET_CONNECTION};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowLongPtrW, GetWindowThreadProcessId, GWL_STYLE, WS_CAPTION,
    WS_POPUP,
};

#[derive(Debug, Clone)]
pub struct SystemSnapshot {
    pub active_app: String,
    pub clock_text: String,
    pub wifi_connected: bool,
    pub battery_percent: Option<u8>,
    pub battery_charging: bool,
}

impl Default for SystemSnapshot {
    fn default() -> Self {
        Self {
            active_app: "Finder".to_string(),
            clock_text: format_local_clock(),
            wifi_connected: true,
            battery_percent: None,
            battery_charging: false,
        }
    }
}

/// Formats the macOS Tahoe 26 Menu Bar date & time (e.g. `Thu Jun 12  2:56 PM`).
pub fn format_local_clock() -> String {
    unsafe {
        let st = GetLocalTime();
        let dow = match st.wDayOfWeek {
            0 => "Sun",
            1 => "Mon",
            2 => "Tue",
            3 => "Wed",
            4 => "Thu",
            5 => "Fri",
            _ => "Sat",
        };
        let mon = match st.wMonth {
            1 => "Jan",
            2 => "Feb",
            3 => "Mar",
            4 => "Apr",
            5 => "May",
            6 => "Jun",
            7 => "Jul",
            8 => "Aug",
            9 => "Sep",
            10 => "Oct",
            11 => "Nov",
            _ => "Dec",
        };
        let (hour12, ampm) = match st.wHour {
            0 => (12, "AM"),
            1..=11 => (st.wHour, "AM"),
            12 => (12, "PM"),
            _ => (st.wHour - 12, "PM"),
        };
        format!("{} {} {}  {}:{:02} {}", dow, mon, st.wDay, hour12, st.wMinute, ampm)
    }
}

pub fn query_active_app_name(previous: &str) -> String {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_invalid() {
            return previous.to_string();
        }
        let cls = get_window_class_name(fg);
        if matches!(cls.as_str(), "Progman" | "WorkerW") {
            return "Finder".to_string();
        }
        if is_excluded_window_class(&cls) {
            return previous.to_string();
        }
        let style = GetWindowLongPtrW(fg, GWL_STYLE) as u32;
        if (style & WS_POPUP.0) != 0 && (style & WS_CAPTION.0) != WS_CAPTION.0 {
            return previous.to_string();
        }

        let mut pid = 0u32;
        GetWindowThreadProcessId(fg, Some(&mut pid));
        if pid == 0 {
            return previous.to_string();
        }

        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return previous.to_string();
        };

        let mut buf = [0u16; 520];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);

        if !ok || len == 0 {
            return previous.to_string();
        }

        let path_str = String::from_utf16_lossy(&buf[..len as usize]);
        let stem = Path::new(&path_str)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Finder");

        friendly_app_name(stem)
    }
}

fn friendly_app_name(stem: &str) -> String {
    match stem.to_ascii_lowercase().as_str() {
        "explorer" => "Finder".to_string(),
        "glassforge" => "GlassForge".to_string(),
        "code" => "VS Code".to_string(),
        "msedge" => "Safari".to_string(),
        "chrome" => "Chrome".to_string(),
        "firefox" => "Firefox".to_string(),
        "brave" => "Brave".to_string(),
        "windowsterminal" | "wt" => "Terminal".to_string(),
        "powershell" | "pwsh" => "PowerShell".to_string(),
        "cmd" => "Terminal".to_string(),
        "notepad" => "Notes".to_string(),
        "systemsettings" => "System Settings".to_string(),
        "taskmgr" => "Activity Monitor".to_string(),
        "discord" => "Discord".to_string(),
        "spotify" => "Spotify".to_string(),
        "slack" => "Slack".to_string(),
        "devenv" => "Visual Studio".to_string(),
        _ => {
            let mut chars = stem.chars();
            match chars.next() {
                None => "Finder".to_string(),
                Some(first) => {
                    let mut s = first.to_uppercase().to_string();
                    s.push_str(chars.as_str());
                    if s.len() > 20 {
                        s.truncate(20);
                    }
                    s
                }
            }
        }
    }
}

pub fn query_system_snapshot(previous_app: &str) -> SystemSnapshot {
    let active_app = query_active_app_name(previous_app);
    let clock_text = format_local_clock();

    let wifi_connected = unsafe {
        let mut flags = INTERNET_CONNECTION::default();
        InternetGetConnectedState(&mut flags, 0).is_ok()
    };

    let (battery_percent, battery_charging) = unsafe {
        let mut sps = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut sps).is_ok() {
            let pct = if sps.BatteryLifePercent <= 100 && (sps.BatteryFlag & 128) == 0 {
                Some(sps.BatteryLifePercent)
            } else {
                None
            };
            let charging = sps.ACLineStatus == 1 || (sps.BatteryFlag & 8) != 0;
            (pct, charging)
        } else {
            (None, true)
        }
    };

    SystemSnapshot {
        active_app,
        clock_text,
        wifi_connected,
        battery_percent,
        battery_charging,
    }
}
