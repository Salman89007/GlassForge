use std::path::Path;
use std::time::{Duration, Instant};

use glassforge_common::system::{
    get_default_audio_device_name, get_display_brightness_pct, get_master_volume_pct,
    get_radio_states, is_master_muted, query_bluetooth_devices, query_wifi_ssid,
};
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
    pub active_hwnd: isize,
    pub clock_text: String,
    pub wifi_connected: bool,
    pub wifi_radio_on: bool,
    pub wifi_available: bool,
    pub wifi_ssid: String,
    pub bt_radio_on: bool,
    pub bt_available: bool,
    pub bt_connected_count: usize,
    pub active_audio_device: String,
    pub volume_pct: u32,
    pub volume_muted: bool,
    pub brightness_pct: u32,
    pub battery_percent: Option<u8>,
    pub battery_charging: bool,
    pub last_slow_poll: Option<Instant>,
}

impl Default for SystemSnapshot {
    fn default() -> Self {
        Self {
            active_app: "Finder".to_string(),
            active_hwnd: 0,
            clock_text: format_local_clock(),
            wifi_connected: true,
            wifi_radio_on: true,
            wifi_available: true,
            wifi_ssid: "Wi-Fi".to_string(),
            bt_radio_on: true,
            bt_available: true,
            bt_connected_count: 0,
            active_audio_device: "System Speakers".to_string(),
            volume_pct: 68,
            volume_muted: false,
            brightness_pct: 88,
            battery_percent: None,
            battery_charging: true,
            last_slow_poll: None,
        }
    }
}

/// Formats authentic macOS Menu Bar date & time (e.g. `Sat Feb 15  12:45 PM`).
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
        format!(
            "{} {} {}  {}:{:02} {}",
            dow, mon, st.wDay, hour12, st.wMinute, ampm
        )
    }
}

pub fn query_active_app(previous_name: &str, previous_hwnd: isize) -> (String, isize) {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_invalid() {
            return (previous_name.to_string(), previous_hwnd);
        }
        let cls = get_window_class_name(fg);
        if matches!(cls.as_str(), "Progman" | "WorkerW") {
            return ("Finder".to_string(), 0);
        }
        if is_excluded_window_class(&cls) {
            return (previous_name.to_string(), previous_hwnd);
        }
        let style = GetWindowLongPtrW(fg, GWL_STYLE) as u32;
        if (style & WS_POPUP.0) != 0 && (style & WS_CAPTION.0) != WS_CAPTION.0 {
            return (previous_name.to_string(), previous_hwnd);
        }

        let mut pid = 0u32;
        GetWindowThreadProcessId(fg, Some(&mut pid));
        if pid == 0 {
            return (previous_name.to_string(), previous_hwnd);
        }

        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return (previous_name.to_string(), previous_hwnd);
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
            return (previous_name.to_string(), previous_hwnd);
        }

        let path_str = String::from_utf16_lossy(&buf[..len as usize]);
        let stem = Path::new(&path_str)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Finder");

        (friendly_app_name(stem), fg.0 as isize)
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
        "winword" => "Word".to_string(),
        "excel" => "Excel".to_string(),
        "powerpnt" => "PowerPoint".to_string(),
        "discord" => "Discord".to_string(),
        "spotify" => "Music".to_string(),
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

pub fn query_system_snapshot(prev: &SystemSnapshot, fallback_brightness: u32) -> SystemSnapshot {
    let (active_app, active_hwnd) = query_active_app(&prev.active_app, prev.active_hwnd);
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

    let volume_pct = get_master_volume_pct().unwrap_or(prev.volume_pct);
    let volume_muted = is_master_muted();

    let need_slow = prev
        .last_slow_poll
        .map(|t| t.elapsed() >= Duration::from_secs(4))
        .unwrap_or(true);

    let (
        wifi_ssid,
        wifi_radio_on,
        wifi_available,
        bt_radio_on,
        bt_available,
        bt_connected_count,
        active_audio_device,
        brightness_pct,
        last_slow_poll,
    ) = if need_slow {
        let radios = get_radio_states();
        let wifi_on = if radios.wifi_available {
            radios.wifi_on
        } else {
            wifi_connected
        };
        let ssid = if wifi_connected && wifi_on {
            query_wifi_ssid().unwrap_or_else(|| "Connected".to_string())
        } else if !wifi_on {
            "Off".to_string()
        } else {
            "Not Connected".to_string()
        };
        let bt_on = if radios.bluetooth_available {
            radios.bluetooth_on
        } else {
            false
        };
        let bt_conn = if bt_on {
            query_bluetooth_devices().iter().filter(|d| d.connected).count()
        } else {
            0
        };
        let audio_name = get_default_audio_device_name()
            .unwrap_or_else(|| prev.active_audio_device.clone());
        let bright = get_display_brightness_pct().unwrap_or(fallback_brightness.clamp(20, 100));
        (
            ssid,
            wifi_on,
            radios.wifi_available,
            bt_on,
            radios.bluetooth_available,
            bt_conn,
            audio_name,
            bright,
            Some(Instant::now()),
        )
    } else {
        (
            prev.wifi_ssid.clone(),
            prev.wifi_radio_on,
            prev.wifi_available,
            prev.bt_radio_on,
            prev.bt_available,
            prev.bt_connected_count,
            prev.active_audio_device.clone(),
            prev.brightness_pct,
            prev.last_slow_poll,
        )
    };

    SystemSnapshot {
        active_app,
        active_hwnd,
        clock_text,
        wifi_connected: wifi_connected && wifi_radio_on,
        wifi_radio_on,
        wifi_available,
        wifi_ssid,
        bt_radio_on,
        bt_available,
        bt_connected_count,
        active_audio_device,
        volume_pct,
        volume_muted,
        brightness_pct,
        battery_percent,
        battery_charging,
        last_slow_poll,
    }
}
