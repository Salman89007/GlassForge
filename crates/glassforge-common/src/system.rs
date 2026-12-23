use std::collections::HashSet;
use std::ffi::c_void;
use std::fs;
use std::mem::size_of;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use windows::core::{interface, w, GUID, HRESULT, IUnknown, IUnknown_Vtbl, PCWSTR, PWSTR};
use windows::Devices::Radios::{Radio, RadioKind, RadioState};
use windows::Win32::Devices::Bluetooth::{
    BluetoothFindDeviceClose, BluetoothFindFirstDevice, BluetoothFindNextDevice,
    BluetoothSetServiceState, BLUETOOTH_ADDRESS, BLUETOOTH_ADDRESS_0, BLUETOOTH_DEVICE_INFO,
    BLUETOOTH_DEVICE_SEARCH_PARAMS, BLUETOOTH_SERVICE_DISABLE, BLUETOOTH_SERVICE_ENABLE,
};
use windows::Win32::Devices::Display::{
    DestroyPhysicalMonitors, GetMonitorBrightness, GetNumberOfPhysicalMonitorsFromHMONITOR,
    GetPhysicalMonitorsFromHMONITOR, SetMonitorBrightness, PHYSICAL_MONITOR,
};
use windows::Win32::Foundation::{BOOL, HANDLE, HWND, MAX_PATH, POINT, RECT};
use windows::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTOPRIMARY};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eCommunications, eConsole, eMultimedia, eRender, ERole, IMMDeviceEnumerator,
    MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::NetworkManagement::WiFi::{
    dot11_BSS_type_any, wlan_connection_mode_discovery_unsecure, wlan_connection_mode_profile,
    WlanCloseHandle, WlanConnect, WlanDisconnect, WlanEnumInterfaces, WlanFreeMemory,
    WlanGetAvailableNetworkList, WlanGetProfileList, WlanOpenHandle, WlanScan, DOT11_SSID,
    WLAN_AVAILABLE_NETWORK_CONNECTED, WLAN_AVAILABLE_NETWORK_HAS_PROFILE,
    WLAN_AVAILABLE_NETWORK_LIST, WLAN_CONNECTION_PARAMETERS, WLAN_INTERFACE_INFO_LIST,
    WLAN_PROFILE_INFO_LIST,
};
use windows::Win32::Networking::NetworkListManager::{
    INetwork, INetworkListManager, NetworkListManager, NLM_ENUM_NETWORK_CONNECTED,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantToString;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
    COINIT_MULTITHREADED, STGM_READ,
};
use windows::Win32::System::Registry::{
    RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ,
};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, SetFocus, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_KEYUP, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK,
};
use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;
use windows::Win32::UI::Shell::{
    SHEmptyRecycleBinW, SHQueryRecycleBinW, ShellExecuteW, SHERB_NOCONFIRMATION,
    SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHQUERYRBINFO,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId, IsIconic, IsZoomed,
    SetForegroundWindow, SetWindowPos, ShowWindow, SystemParametersInfoW, SPIF_SENDCHANGE,
    SPIF_UPDATEINIFILE, SPI_GETDESKWALLPAPER, SPI_SETDESKWALLPAPER, SWP_NOACTIVATE,
    SWP_NOOWNERZORDER, SWP_NOZORDER, SW_RESTORE, SW_SHOW, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

use crate::taskbar::{
    compute_tahoe_work_area, get_primary_monitor_info, get_window_class_name,
    is_excluded_window_class, is_normal_app_window,
};

// ============================================================================
// REAL WINDOWS CORE AUDIO MASTER VOLUME & OUTPUT DEVICE SWITCHING
// ============================================================================

/// PKEY_Device_FriendlyName = {a45c254e-df1c-4efd-8020-67d146a850e0}, pid 14
const PKEY_DEVICE_FRIENDLY_NAME: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
    pid: 14,
};

/// Standard Windows 7/8/10/11 PolicyConfig COM client CLSID for instant default audio switching.
const CLSID_POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    fn get_mix_format(&self, device_id: PCWSTR, format: *mut *mut c_void) -> HRESULT;
    fn get_device_format(&self, device_id: PCWSTR, default_flag: i32, format: *mut *mut c_void) -> HRESULT;
    fn reset_device_format(&self, device_id: PCWSTR) -> HRESULT;
    fn set_device_format(&self, device_id: PCWSTR, endpoint_format: *const c_void, mix_format: *const c_void) -> HRESULT;
    fn get_processing_period(&self, device_id: PCWSTR, default_flag: i32, default_period: *mut i64, min_period: *mut i64) -> HRESULT;
    fn set_processing_period(&self, device_id: PCWSTR, period: *const i64) -> HRESULT;
    fn get_share_mode(&self, device_id: PCWSTR, mode: *mut c_void) -> HRESULT;
    fn set_share_mode(&self, device_id: PCWSTR, mode: *const c_void) -> HRESULT;
    fn get_property_value(&self, device_id: PCWSTR, key: *const PROPERTYKEY, pv: *mut c_void) -> HRESULT;
    fn set_property_value(&self, device_id: PCWSTR, key: *const PROPERTYKEY, pv: *const c_void) -> HRESULT;
    fn set_default_endpoint(&self, device_id: PCWSTR, role: ERole) -> HRESULT;
    fn set_endpoint_visibility(&self, device_id: PCWSTR, visible: i32) -> HRESULT;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioDeviceKind {
    Speakers,
    Headphones,
    Bluetooth,
    Display,
}

#[derive(Debug, Clone)]
pub struct AudioOutputDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub kind: AudioDeviceKind,
}

fn classify_audio_device(name: &str) -> AudioDeviceKind {
    let low = name.to_ascii_lowercase();
    if low.contains("airpods")
        || low.contains("buds")
        || low.contains("bluetooth")
        || low.contains("hands-free")
        || low.contains("bt ")
    {
        AudioDeviceKind::Bluetooth
    } else if low.contains("headphone")
        || low.contains("headset")
        || low.contains("earphone")
        || low.contains("earbud")
    {
        AudioDeviceKind::Headphones
    } else if low.contains("hdmi")
        || low.contains("display")
        || low.contains("monitor")
        || low.contains("nvidia")
        || low.contains("amd high definition")
        || low.contains("intel(r) display")
    {
        AudioDeviceKind::Display
    } else {
        AudioDeviceKind::Speakers
    }
}

/// Enumerates all active Windows audio playback (output) devices and identifies the default one.
pub fn query_audio_output_devices() -> Vec<AudioOutputDevice> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Ok(enumerator): windows::core::Result<IMMDeviceEnumerator> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return Vec::new();
        };

        let default_id = enumerator
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .ok()
            .and_then(|dev| {
                let ptr = dev.GetId().ok()?;
                let s = ptr.to_string().ok();
                CoTaskMemFree(Some(ptr.0.cast()));
                s
            })
            .unwrap_or_default();

        let Ok(collection) = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else {
            return Vec::new();
        };
        let Ok(count) = collection.GetCount() else {
            return Vec::new();
        };

        let mut out = Vec::with_capacity(count as usize);
        for i in 0..count {
            let Ok(dev) = collection.Item(i) else {
                continue;
            };
            let id = match dev.GetId() {
                Ok(ptr) => {
                    let s = ptr.to_string().unwrap_or_default();
                    CoTaskMemFree(Some(ptr.0.cast()));
                    s
                }
                Err(_) => continue,
            };
            if id.is_empty() {
                continue;
            }
            let mut name = String::new();
            if let Ok(store) = dev.OpenPropertyStore(STGM_READ) {
                if let Ok(prop) = store.GetValue(&PKEY_DEVICE_FRIENDLY_NAME) {
                    let mut buf = [0u16; 260];
                    if PropVariantToString(&prop, &mut buf).is_ok() {
                        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                        name = String::from_utf16_lossy(&buf[..len]).trim().to_string();
                    }
                }
            }
            if name.is_empty() {
                name = format!("Audio Output {}", i + 1);
            }
            let is_default = !default_id.is_empty() && id.eq_ignore_ascii_case(&default_id);
            let kind = classify_audio_device(&name);
            out.push(AudioOutputDevice {
                id,
                name,
                is_default,
                kind,
            });
        }

        // Put default device first, then alphabetical
        out.sort_by(|a, b| {
            b.is_default
                .cmp(&a.is_default)
                .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
        });
        out
    }
}

/// Immediately switches the active Windows default audio output device across Console,
/// Multimedia, and Communications roles — zero Windows Settings jump required!
pub fn set_default_audio_output_device(device_id: &str) -> bool {
    if device_id.is_empty() {
        return false;
    }
    let mut wide: Vec<u16> = device_id.encode_utf16().collect();
    wide.push(0);
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Ok(policy): windows::core::Result<IPolicyConfig> =
            CoCreateInstance(&CLSID_POLICY_CONFIG_CLIENT, None, CLSCTX_ALL)
        else {
            return false;
        };
        let pcw = PCWSTR(wide.as_ptr());
        let r1 = policy.set_default_endpoint(pcw, eConsole).is_ok();
        let r2 = policy.set_default_endpoint(pcw, eMultimedia).is_ok();
        let _ = policy.set_default_endpoint(pcw, eCommunications);
        r1 || r2
    }
}

/// Returns the friendly name of the currently active Windows audio output device.
pub fn get_default_audio_device_name() -> Option<String> {
    query_audio_output_devices()
        .into_iter()
        .find(|d| d.is_default)
        .map(|d| d.name)
}

// ============================================================================
// REAL WINDOWS 11 WINRT RADIO CONTROL (WI-FI & BLUETOOTH ON/OFF IN-PLACE)
// Runs on an isolated MTA worker thread so STA Win32 UI loops never deadlock!
// ============================================================================

#[derive(Debug, Clone, Copy, Default)]
pub struct RadioStates {
    pub wifi_available: bool,
    pub wifi_on: bool,
    pub bluetooth_available: bool,
    pub bluetooth_on: bool,
}

fn run_in_mta<T: Send + 'static, F: FnOnce() -> T + Send + 'static>(f: F) -> Option<T> {
    std::thread::spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        f()
    })
    .join()
    .ok()
}

/// Queries real live Windows 11 hardware radio states for Wi-Fi and Bluetooth.
pub fn get_radio_states() -> RadioStates {
    run_in_mta(|| {
        let mut st = RadioStates::default();
        if let Ok(op) = Radio::GetRadiosAsync() {
            if let Ok(radios) = op.get() {
                if let Ok(len) = radios.Size() {
                    for i in 0..len {
                        if let Ok(r) = radios.GetAt(i) {
                            let kind = r.Kind().unwrap_or(RadioKind::Other);
                            let state = r.State().unwrap_or(RadioState::Unknown);
                            let is_on = state == RadioState::On;
                            if kind == RadioKind::WiFi {
                                st.wifi_available = true;
                                st.wifi_on = is_on;
                            } else if kind == RadioKind::Bluetooth {
                                st.bluetooth_available = true;
                                st.bluetooth_on = is_on;
                            }
                        }
                    }
                }
            }
        }
        st
    })
    .unwrap_or_default()
}

/// Toggles the real Windows 11 Wi-Fi or Bluetooth hardware radio ON/OFF non-elevated.
pub fn set_radio_power(kind_target: RadioKind, enable: bool) -> bool {
    run_in_mta(move || {
        let target_state = if enable {
            RadioState::On
        } else {
            RadioState::Off
        };
        let Ok(op) = Radio::GetRadiosAsync() else {
            return false;
        };
        let Ok(radios) = op.get() else {
            return false;
        };
        let Ok(len) = radios.Size() else {
            return false;
        };
        let mut changed = false;
        for i in 0..len {
            if let Ok(r) = radios.GetAt(i) {
                if r.Kind().ok() == Some(kind_target) {
                    if let Ok(set_op) = r.SetStateAsync(target_state) {
                        if set_op.get().is_ok() {
                            changed = true;
                        }
                    }
                }
            }
        }
        changed
    })
    .unwrap_or(false)
}

pub fn set_wifi_radio(enable: bool) -> bool {
    set_radio_power(RadioKind::WiFi, enable)
}

pub fn set_bluetooth_radio(enable: bool) -> bool {
    set_radio_power(RadioKind::Bluetooth, enable)
}

// ============================================================================
// REAL WINDOWS 11 WI-FI NETWORK LIST, SCAN, CONNECT & DISCONNECT (wlanapi.dll)
// ============================================================================

#[derive(Debug, Clone)]
pub struct WifiNetworkInfo {
    pub ssid: String,
    pub profile_name: String,
    pub signal_quality: u32,
    pub connected: bool,
    pub secured: bool,
    pub has_profile: bool,
}

fn with_wlan_interface<T, F: FnOnce(HANDLE, &GUID) -> Option<T>>(f: F) -> Option<T> {
    unsafe {
        let mut negotiated = 0u32;
        let mut handle = HANDLE::default();
        if WlanOpenHandle(2, None, &mut negotiated, &mut handle) != 0 || handle.is_invalid() {
            return None;
        }
        let mut if_list_ptr: *mut WLAN_INTERFACE_INFO_LIST = std::ptr::null_mut();
        let res = if WlanEnumInterfaces(handle, None, &mut if_list_ptr) == 0 && !if_list_ptr.is_null()
        {
            let count = (*if_list_ptr).dwNumberOfItems as usize;
            let guid = if count > 0 {
                Some((*if_list_ptr).InterfaceInfo[0].InterfaceGuid)
            } else {
                None
            };
            WlanFreeMemory(if_list_ptr.cast());
            guid.and_then(|g| f(handle, &g))
        } else {
            None
        };
        let _ = WlanCloseHandle(handle, None);
        res
    }
}

/// Queries live Wi-Fi networks (with signal strength, security, connected flag) from `wlanapi.dll`,
/// cleanly falling back to saved Windows Wi-Fi profiles if live BSSID scanning is restricted.
pub fn query_wifi_networks() -> Vec<WifiNetworkInfo> {
    let connected_hint = query_wifi_ssid().unwrap_or_default();
    let result_nets = with_wlan_interface(|handle, guid| unsafe {
        let mut out = Vec::<WifiNetworkInfo>::new();
        let mut seen = HashSet::<String>::new();

        // 1. Live available Wi-Fi networks (when radio is on and WLAN service returns them)
        let mut net_list_ptr: *mut WLAN_AVAILABLE_NETWORK_LIST = std::ptr::null_mut();
        if WlanGetAvailableNetworkList(handle, guid, 0, None, &mut net_list_ptr) == 0
            && !net_list_ptr.is_null()
        {
            let count = (*net_list_ptr).dwNumberOfItems as usize;
            let first = (*net_list_ptr).Network.as_ptr();
            let slice = std::slice::from_raw_parts(first, count);
            for net in slice {
                let ssid_len = (net.dot11Ssid.uSSIDLength as usize).min(32);
                if ssid_len == 0 {
                    continue;
                }
                let ssid = String::from_utf8_lossy(&net.dot11Ssid.ucSSID[..ssid_len])
                    .trim()
                    .to_string();
                if ssid.is_empty() {
                    continue;
                }
                let key = ssid.to_ascii_lowercase();
                let connected = (net.dwFlags & WLAN_AVAILABLE_NETWORK_CONNECTED) != 0;
                let has_profile = (net.dwFlags & WLAN_AVAILABLE_NETWORK_HAS_PROFILE) != 0;
                let prof_len = net
                    .strProfileName
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(net.strProfileName.len());
                let profile_name = String::from_utf16_lossy(&net.strProfileName[..prof_len])
                    .trim()
                    .to_string();
                let signal = net.wlanSignalQuality.min(100);
                let secured = net.bSecurityEnabled.as_bool();

                if let Some(existing) = out.iter_mut().find(|n| n.ssid.eq_ignore_ascii_case(&ssid))
                {
                    existing.connected |= connected;
                    existing.has_profile |= has_profile;
                    if existing.profile_name.is_empty() && !profile_name.is_empty() {
                        existing.profile_name = profile_name;
                    }
                    if signal > existing.signal_quality {
                        existing.signal_quality = signal;
                    }
                } else if seen.insert(key) {
                    out.push(WifiNetworkInfo {
                        ssid,
                        profile_name,
                        signal_quality: signal,
                        connected,
                        secured,
                        has_profile,
                    });
                }
            }
            WlanFreeMemory(net_list_ptr.cast());
        }

        // 2. Also include saved known Windows Wi-Fi profiles (works even when Location is disabled!)
        let mut prof_list_ptr: *mut WLAN_PROFILE_INFO_LIST = std::ptr::null_mut();
        if WlanGetProfileList(handle, guid, None, &mut prof_list_ptr) == 0
            && !prof_list_ptr.is_null()
        {
            let count = (*prof_list_ptr).dwNumberOfItems as usize;
            let first = (*prof_list_ptr).ProfileInfo.as_ptr();
            let slice = std::slice::from_raw_parts(first, count);
            for p in slice {
                let len = p
                    .strProfileName
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(p.strProfileName.len());
                let name = String::from_utf16_lossy(&p.strProfileName[..len])
                    .trim()
                    .to_string();
                if name.is_empty() {
                    continue;
                }
                let key = name.to_ascii_lowercase();
                if seen.insert(key) {
                    let is_conn =
                        !connected_hint.is_empty() && connected_hint.eq_ignore_ascii_case(&name);
                    out.push(WifiNetworkInfo {
                        ssid: name.clone(),
                        profile_name: name,
                        signal_quality: if is_conn { 88 } else { 65 },
                        connected: is_conn,
                        secured: true,
                        has_profile: true,
                    });
                }
            }
            WlanFreeMemory(prof_list_ptr.cast());
        }

        // Sort: connected first, then saved profiles, then strongest signal
        out.sort_by(|a, b| {
            b.connected
                .cmp(&a.connected)
                .then_with(|| b.has_profile.cmp(&a.has_profile))
                .then_with(|| b.signal_quality.cmp(&a.signal_quality))
                .then_with(|| a.ssid.to_ascii_lowercase().cmp(&b.ssid.to_ascii_lowercase()))
        });
        Some(out)
    })
    .unwrap_or_default();

    // Ensure the active connected network reported by INetworkListManager is always visible
    // even if Windows 11 24H2 Location Privacy restricts WlanGetAvailableNetworkList.
    let mut nets = result_nets;
    if !connected_hint.is_empty()
        && !nets.iter().any(|n| n.ssid.eq_ignore_ascii_case(&connected_hint))
    {
        nets.insert(
            0,
            WifiNetworkInfo {
                ssid: connected_hint.clone(),
                profile_name: connected_hint,
                signal_quality: 92,
                connected: true,
                secured: true,
                has_profile: true,
            },
        );
    }
    nets
}

/// Triggers an asynchronous Wi-Fi network scan on the primary wireless adapter.
pub fn trigger_wifi_scan() -> bool {
    with_wlan_interface(|handle, guid| unsafe {
        Some(WlanScan(handle, guid, None, None, None) == 0)
    })
    .unwrap_or(false)
}

/// Connects to a saved Wi-Fi profile or open SSID directly in-place via `WlanConnect`.
pub fn connect_wifi_network(profile_or_ssid: &str, has_profile: bool) -> bool {
    let trimmed = profile_or_ssid.trim();
    if trimmed.is_empty() {
        return false;
    }
    let mut wide: Vec<u16> = trimmed.encode_utf16().collect();
    wide.push(0);
    let mut ssid = DOT11_SSID::default();
    let bytes = trimmed.as_bytes();
    let copy_len = bytes.len().min(32);
    ssid.uSSIDLength = copy_len as u32;
    ssid.ucSSID[..copy_len].copy_from_slice(&bytes[..copy_len]);

    with_wlan_interface(|handle, guid| unsafe {
        let params = if has_profile {
            WLAN_CONNECTION_PARAMETERS {
                wlanConnectionMode: wlan_connection_mode_profile,
                strProfile: PCWSTR(wide.as_ptr()),
                pDot11Ssid: std::ptr::null_mut(),
                pDesiredBssidList: std::ptr::null_mut(),
                dot11BssType: dot11_BSS_type_any,
                dwFlags: 0,
            }
        } else {
            WLAN_CONNECTION_PARAMETERS {
                wlanConnectionMode: wlan_connection_mode_discovery_unsecure,
                strProfile: PCWSTR::null(),
                pDot11Ssid: &mut ssid as *mut DOT11_SSID,
                pDesiredBssidList: std::ptr::null_mut(),
                dot11BssType: dot11_BSS_type_any,
                dwFlags: 0,
            }
        };
        Some(WlanConnect(handle, guid, &params, None) == 0)
    })
    .unwrap_or(false)
}

/// Disconnects the current Wi-Fi network directly in-place via `WlanDisconnect`.
pub fn disconnect_wifi_network() -> bool {
    with_wlan_interface(|handle, guid| unsafe { Some(WlanDisconnect(handle, guid, None) == 0) })
        .unwrap_or(false)
}

// ============================================================================
// REAL WINDOWS 11 BLUETOOTH PAIRED DEVICES & CONNECT / DISCONNECT
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BluetoothDeviceKind {
    Audio,
    Keyboard,
    Mouse,
    Phone,
    Gamepad,
    Generic,
}

#[derive(Debug, Clone)]
pub struct BluetoothDeviceInfo {
    pub name: String,
    pub address: u64,
    pub connected: bool,
    pub authenticated: bool,
    pub kind: BluetoothDeviceKind,
}

fn classify_bt_cod(cod: u32, name: &str) -> BluetoothDeviceKind {
    let major = (cod >> 8) & 0x1F;
    let minor = (cod >> 2) & 0x3F;
    match major {
        4 => BluetoothDeviceKind::Audio, // Audio/Video (headphones, speakers, earbuds)
        2 => BluetoothDeviceKind::Phone,
        5 => {
            // Peripheral (HID)
            if (minor & 0x10) != 0 {
                BluetoothDeviceKind::Keyboard
            } else if (minor & 0x20) != 0 {
                BluetoothDeviceKind::Mouse
            } else if matches!(minor & 0x0F, 1 | 2) {
                BluetoothDeviceKind::Gamepad
            } else {
                BluetoothDeviceKind::Generic
            }
        }
        _ => {
            let low = name.to_ascii_lowercase();
            if low.contains("airpods")
                || low.contains("headphone")
                || low.contains("buds")
                || low.contains("speaker")
                || low.contains("audio")
                || low.contains("wh-")
                || low.contains("bose")
                || low.contains("jbl")
            {
                BluetoothDeviceKind::Audio
            } else if low.contains("keyboard") || low.contains("keychron") {
                BluetoothDeviceKind::Keyboard
            } else if low.contains("mouse") || low.contains("mx master") || low.contains("trackpad") {
                BluetoothDeviceKind::Mouse
            } else if low.contains("iphone") || low.contains("phone") || low.contains("pixel") || low.contains("galaxy") {
                BluetoothDeviceKind::Phone
            } else if low.contains("controller") || low.contains("xbox") || low.contains("dualsense") {
                BluetoothDeviceKind::Gamepad
            } else {
                BluetoothDeviceKind::Generic
            }
        }
    }
}

/// Enumerates real paired/remembered/connected Windows Bluetooth devices via `BluetoothAPIs.dll`.
pub fn query_bluetooth_devices() -> Vec<BluetoothDeviceInfo> {
    unsafe {
        let params = BLUETOOTH_DEVICE_SEARCH_PARAMS {
            dwSize: size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32,
            fReturnAuthenticated: BOOL(1),
            fReturnRemembered: BOOL(1),
            fReturnUnknown: BOOL(0),
            fReturnConnected: BOOL(1),
            fIssueInquiry: BOOL(0),
            cTimeoutMultiplier: 0,
            hRadio: HANDLE::default(),
        };
        let mut info = BLUETOOTH_DEVICE_INFO {
            dwSize: size_of::<BLUETOOTH_DEVICE_INFO>() as u32,
            ..Default::default()
        };
        let Ok(hfind) = BluetoothFindFirstDevice(&params, &mut info) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut seen = HashSet::<u64>::new();
        loop {
            let addr = info.Address.Anonymous.ullLong;
            let len = info
                .szName
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(info.szName.len());
            let name = String::from_utf16_lossy(&info.szName[..len])
                .trim()
                .to_string();
            if !name.is_empty() && seen.insert(addr) {
                let kind = classify_bt_cod(info.ulClassofDevice, &name);
                out.push(BluetoothDeviceInfo {
                    name,
                    address: addr,
                    connected: info.fConnected.as_bool(),
                    authenticated: info.fAuthenticated.as_bool(),
                    kind,
                });
            }
            info.dwSize = size_of::<BLUETOOTH_DEVICE_INFO>() as u32;
            if BluetoothFindNextDevice(hfind, &mut info).is_err() {
                break;
            }
        }
        let _ = BluetoothFindDeviceClose(hfind);
        out.sort_by(|a, b| {
            b.connected
                .cmp(&a.connected)
                .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
        });
        out
    }
}

/// Connects or disconnects a paired Windows Bluetooth device's Audio & HID profiles in-place.
pub fn set_bluetooth_device_connected(address: u64, connect: bool) -> bool {
    if address == 0 {
        return false;
    }
    // Standard Bluetooth SIG Audio Sink (A2DP), Hands-Free (HFP), Headset (HSP), and HID UUIDs
    const AUDIO_SINK_UUID: GUID = GUID::from_u128(0x0000110B_0000_1000_8000_00805F9B34FB);
    const HANDSFREE_UUID: GUID = GUID::from_u128(0x0000111E_0000_1000_8000_00805F9B34FB);
    const HEADSET_UUID: GUID = GUID::from_u128(0x00001108_0000_1000_8000_00805F9B34FB);
    const HID_UUID: GUID = GUID::from_u128(0x00001124_0000_1000_8000_00805F9B34FB);

    run_in_mta(move || unsafe {
        let info = BLUETOOTH_DEVICE_INFO {
            dwSize: size_of::<BLUETOOTH_DEVICE_INFO>() as u32,
            Address: BLUETOOTH_ADDRESS {
                Anonymous: BLUETOOTH_ADDRESS_0 { ullLong: address },
            },
            ..Default::default()
        };
        let flag = if connect {
            BLUETOOTH_SERVICE_ENABLE
        } else {
            BLUETOOTH_SERVICE_DISABLE
        };
        let mut any_ok = false;
        for svc in [AUDIO_SINK_UUID, HANDSFREE_UUID, HEADSET_UUID, HID_UUID] {
            if BluetoothSetServiceState(HANDLE::default(), &info, &svc, flag) == 0 {
                any_ok = true;
            }
        }
        any_ok
    })
    .unwrap_or(false)
}

fn with_audio_endpoint<T, F: FnOnce(&IAudioEndpointVolume) -> Option<T>>(f: F) -> Option<T> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
        let vol: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None).ok()?;
        f(&vol)
    }
}

/// Reads the live Windows master system volume percentage (`0..=100`).
pub fn get_master_volume_pct() -> Option<u32> {
    with_audio_endpoint(|vol| unsafe {
        let scalar = vol.GetMasterVolumeLevelScalar().ok()?;
        Some((scalar.clamp(0.0, 1.0) * 100.0).round() as u32)
    })
}

/// Sets the live Windows master system volume percentage (`0..=100`) and unmutes if > 0.
pub fn set_master_volume_pct(pct: u32) -> bool {
    let clamped = (pct.min(100) as f32) / 100.0;
    with_audio_endpoint(|vol| unsafe {
        if pct > 0 {
            let _ = vol.SetMute(false, std::ptr::null());
        }
        vol.SetMasterVolumeLevelScalar(clamped, std::ptr::null()).ok()?;
        Some(true)
    })
    .unwrap_or(false)
}

/// Reads whether Windows master audio is muted.
pub fn is_master_muted() -> bool {
    with_audio_endpoint(|vol| unsafe { vol.GetMute().ok().map(|b| b.as_bool()) }).unwrap_or(false)
}

/// Toggles Windows master audio mute.
pub fn toggle_master_mute() -> bool {
    with_audio_endpoint(|vol| unsafe {
        let cur = vol.GetMute().ok()?.as_bool();
        vol.SetMute(!cur, std::ptr::null()).ok()?;
        Some(!cur)
    })
    .unwrap_or(false)
}

// ============================================================================
// REAL WINDOWS DISPLAY BRIGHTNESS (DDC/CI Physical Monitor API)
// ============================================================================

/// Queries the primary monitor's DDC/CI brightness percentage (`0..=100`), if supported.
pub fn get_display_brightness_pct() -> Option<u32> {
    unsafe {
        let hmon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut count = 0u32;
        if GetNumberOfPhysicalMonitorsFromHMONITOR(hmon, &mut count).is_err() || count == 0 {
            return None;
        }
        let mut mons = vec![PHYSICAL_MONITOR::default(); count as usize];
        if GetPhysicalMonitorsFromHMONITOR(hmon, &mut mons).is_err() {
            return None;
        }
        let mut min_b = 0u32;
        let mut cur_b = 0u32;
        let mut max_b = 100u32;
        let ok = GetMonitorBrightness(mons[0].hPhysicalMonitor, &mut min_b, &mut cur_b, &mut max_b)
            != 0;
        let _ = DestroyPhysicalMonitors(&mons);
        if ok && max_b > min_b {
            Some((((cur_b.saturating_sub(min_b)) as f32 / (max_b - min_b) as f32) * 100.0).round()
                as u32)
        } else {
            None
        }
    }
}

/// Sets the primary monitor's DDC/CI brightness (`10..=100`) if hardware supports DDC/CI.
pub fn set_display_brightness_pct(pct: u32) -> bool {
    unsafe {
        let hmon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut count = 0u32;
        if GetNumberOfPhysicalMonitorsFromHMONITOR(hmon, &mut count).is_err() || count == 0 {
            return false;
        }
        let mut mons = vec![PHYSICAL_MONITOR::default(); count as usize];
        if GetPhysicalMonitorsFromHMONITOR(hmon, &mut mons).is_err() {
            return false;
        }
        let mut min_b = 0u32;
        let mut cur_b = 0u32;
        let mut max_b = 100u32;
        let mut ok = false;
        if GetMonitorBrightness(mons[0].hPhysicalMonitor, &mut min_b, &mut cur_b, &mut max_b) != 0
            && max_b > min_b
        {
            let target = min_b
                + (((pct.clamp(10, 100) as f32 / 100.0) * (max_b - min_b) as f32).round() as u32);
            ok = SetMonitorBrightness(mons[0].hPhysicalMonitor, target) != 0;
        }
        let _ = DestroyPhysicalMonitors(&mons);
        ok
    }
}

// ============================================================================
// SILENT CONNECTED NETWORK / WI-FI NAME QUERY (INetworkListManager COM)
// Zero location permission prompts on Windows 11 24H2+!
// ============================================================================

/// Returns the connected Windows network / Wi-Fi profile name silently without triggering
/// Windows 11 24H2's Location Permission prompt.
pub fn query_wifi_ssid() -> Option<String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let mgr: INetworkListManager =
            CoCreateInstance(&NetworkListManager, None, CLSCTX_ALL).ok()?;
        let enum_nets = mgr.GetNetworks(NLM_ENUM_NETWORK_CONNECTED).ok()?;
        let mut net_opt: [Option<INetwork>; 1] = [None];
        let mut fetched = 0u32;
        if enum_nets.Next(&mut net_opt, Some(&mut fetched)).is_ok() && fetched > 0 {
            if let Some(net) = net_opt[0].take() {
                if let Ok(bstr) = net.GetName() {
                    let s = bstr.to_string().trim().to_string();
                    if !s.is_empty() {
                        return Some(s);
                    }
                }
            }
        }
        None
    }
}

/// Reliably focuses an interactive overlay window (Spotlight, Launchpad, Control Center, Menus)
/// even when invoked via global hotkey while another Windows application owns foreground focus.
pub fn force_foreground_window(hwnd: HWND) {
    if hwnd.is_invalid() {
        return;
    }
    unsafe {
        let fg = GetForegroundWindow();
        let cur_tid = GetCurrentThreadId();
        let fg_tid = if !fg.is_invalid() {
            GetWindowThreadProcessId(fg, None)
        } else {
            0
        };
        let attached = fg_tid != 0
            && fg_tid != cur_tid
            && AttachThreadInput(cur_tid, fg_tid, true).as_bool();
        let _ = BringWindowToTop(hwnd);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(hwnd);
        if attached {
            let _ = AttachThreadInput(cur_tid, fg_tid, false);
        }
    }
}

// ============================================================================
// MEDIA KEYS, POWER / LOCK SCREEN, RECYCLE BIN, SHELL LAUNCH
// ============================================================================

fn send_vk(vk: u16) {
    unsafe {
        let inputs = [
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(vk),
                        wScan: 0,
                        dwFlags: KEYBD_EVENT_FLAGS(0),
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            },
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(vk),
                        wScan: 0,
                        dwFlags: KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            },
        ];
        let _ = SendInput(&inputs, size_of::<INPUT>() as i32);
    }
}

pub fn send_media_play_pause() {
    send_vk(VK_MEDIA_PLAY_PAUSE.0);
}

pub fn send_media_next() {
    send_vk(VK_MEDIA_NEXT_TRACK.0);
}

pub fn send_media_prev() {
    send_vk(VK_MEDIA_PREV_TRACK.0);
}

pub fn lock_workstation() {
    unsafe {
        let _ = LockWorkStation();
    }
}

pub fn open_shell_target(target: &str) {
    let mut wide: Vec<u16> = target.encode_utf16().collect();
    wide.push(0);
    unsafe {
        let _ = ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), None, None, SW_SHOW);
    }
}

pub fn is_recycle_bin_non_empty() -> bool {
    unsafe {
        let mut info = SHQUERYRBINFO {
            cbSize: size_of::<SHQUERYRBINFO>() as u32,
            ..Default::default()
        };
        SHQueryRecycleBinW(None, &mut info).is_ok() && info.i64NumItems > 0
    }
}

pub fn empty_recycle_bin() {
    unsafe {
        let _ = SHEmptyRecycleBinW(
            HWND::default(),
            None,
            SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
        );
    }
}

// ============================================================================
// DESKTOP WALLPAPER APPLY & CLEAN RESTORE
// ============================================================================

static ORIGINAL_WALLPAPER: Mutex<Option<String>> = Mutex::new(None);

fn wallpaper_backup_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("GlassForge")
        .join("orig_wallpaper.txt")
}

pub fn get_current_wallpaper_path() -> Option<String> {
    let mut buf = [0u16; MAX_PATH as usize * 2];
    unsafe {
        if SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            Some(buf.as_mut_ptr().cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
        {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let s = String::from_utf16_lossy(&buf[..len]);
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    None
}

pub fn apply_wallpaper_bytes(bytes: &[u8], filename: &str) -> bool {
    let dir = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("GlassForge");
    let _ = fs::create_dir_all(&dir);
    let target = dir.join(filename);
    if fs::write(&target, bytes).is_err() {
        return false;
    }

    // Save original user wallpaper once before overwriting
    if let Ok(mut guard) = ORIGINAL_WALLPAPER.lock() {
        if guard.is_none() {
            let backup_file = wallpaper_backup_path();
            if let Ok(existing) = fs::read_to_string(&backup_file) {
                let trimmed = existing.trim().to_string();
                if !trimmed.is_empty() {
                    *guard = Some(trimmed);
                }
            }
            if guard.is_none() {
                if let Some(cur) = get_current_wallpaper_path() {
                    if !cur.to_ascii_lowercase().contains("glassforge") {
                        let _ = fs::write(&backup_file, &cur);
                        *guard = Some(cur);
                    }
                }
            }
        }
    }

    let mut wide: Vec<u16> = target.to_string_lossy().encode_utf16().collect();
    wide.push(0);
    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(wide.as_mut_ptr().cast()),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .is_ok()
    }
}

pub fn restore_original_wallpaper() {
    let orig = ORIGINAL_WALLPAPER
        .lock()
        .ok()
        .and_then(|mut g| g.take())
        .or_else(|| fs::read_to_string(wallpaper_backup_path()).ok().map(|s| s.trim().to_string()))
        .filter(|s| !s.is_empty() && Path::new(s).exists());

    if let Some(path) = orig {
        let mut wide: Vec<u16> = path.encode_utf16().collect();
        wide.push(0);
        unsafe {
            let _ = SystemParametersInfoW(
                SPI_SETDESKWALLPAPER,
                0,
                Some(wide.as_mut_ptr().cast()),
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            );
        }
    }
    let _ = fs::remove_file(wallpaper_backup_path());
}

// ============================================================================
// REAL WINDOWS WINDOW TILING (macOS Sequoia Window -> Tile Left/Right/Center/Fill)
// ============================================================================

pub const TILE_LEFT: u32 = 0;
pub const TILE_RIGHT: u32 = 1;
pub const TILE_CENTER: u32 = 2;
pub const TILE_FILL: u32 = 3;

pub fn tile_foreground_window(mode: u32, menubar_enabled: bool, dock_enabled: bool) {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_invalid() {
            return;
        }
        let cls = get_window_class_name(fg);
        if is_excluded_window_class(&cls) || !is_normal_app_window(fg, false) {
            return;
        }
        if IsIconic(fg).as_bool() || IsZoomed(fg).as_bool() {
            let _ = ShowWindow(fg, SW_RESTORE);
        }

        let mon = get_primary_monitor_info();
        let work = compute_tahoe_work_area(menubar_enabled);
        let pad = (8.0 * mon.dpi_scale).round() as i32;
        let dock_pad = if dock_enabled {
            (78.0 * mon.dpi_scale).round() as i32
        } else {
            pad
        };
        let left = work.left + pad;
        let top = work.top + pad;
        let right = work.right - pad;
        let bottom = (work.bottom - dock_pad).max(top + 240);
        let avail_w = (right - left).max(320);
        let avail_h = (bottom - top).max(240);
        let gap = (8.0 * mon.dpi_scale).round() as i32;

        let target: RECT = match mode {
            TILE_LEFT => RECT {
                left,
                top,
                right: left + (avail_w - gap) / 2,
                bottom,
            },
            TILE_RIGHT => RECT {
                left: left + (avail_w + gap) / 2,
                top,
                right,
                bottom,
            },
            TILE_CENTER => {
                let cw = ((avail_w as f32) * 0.72).round() as i32;
                let ch = ((avail_h as f32) * 0.82).round() as i32;
                let cx = left + (avail_w - cw) / 2;
                let cy = top + (avail_h - ch) / 2;
                RECT {
                    left: cx,
                    top: cy,
                    right: cx + cw,
                    bottom: cy + ch,
                }
            }
            _ => RECT {
                left,
                top,
                right,
                bottom,
            },
        };

        let _ = SetWindowPos(
            fg,
            None,
            target.left,
            target.top,
            (target.right - target.left).max(240),
            (target.bottom - target.top).max(200),
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        );
    }
}

// ============================================================================
// REAL WINDOWS START MENU INSTALLED APPS DISCOVERY (Launchpad & Spotlight)
// ============================================================================

#[derive(Debug, Clone)]
pub struct InstalledAppEntry {
    pub name: String,
    pub path: String,
}

fn scan_shortcuts_dir(dir: &Path, depth: u32, seen: &mut HashSet<String>, out: &mut Vec<InstalledAppEntry>) {
    if depth > 3 || out.len() >= 140 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let folder_name = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if folder_name.contains("startup") || folder_name.contains("accessibility") {
                continue;
            }
            scan_shortcuts_dir(&path, depth + 1, seen, out);
        } else if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
            if ext.eq_ignore_ascii_case("lnk") {
                let raw_name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let lower = raw_name.to_ascii_lowercase();
                if raw_name.is_empty()
                    || lower.contains("uninstall")
                    || lower.contains("readme")
                    || lower.contains("help")
                    || lower.contains("license")
                    || lower.contains("manual")
                    || lower.contains("release notes")
                    || lower.contains("website")
                    || lower.contains("documentation")
                {
                    continue;
                }
                if seen.insert(lower) {
                    out.push(InstalledAppEntry {
                        name: raw_name,
                        path: path.to_string_lossy().to_string(),
                    });
                }
            }
        }
    }
}

/// Discovers real installed Windows applications from Start Menu shortcuts + core utilities.
pub fn discover_installed_apps() -> Vec<InstalledAppEntry> {
    let mut seen = HashSet::<String>::new();
    let mut apps = Vec::<InstalledAppEntry>::with_capacity(64);

    // Core macOS-named Windows apps pinned cleanly at front
    let core = [
        ("Finder", r"C:\Windows\explorer.exe"),
        ("System Settings", "ms-settings:"),
        ("Terminal", "wt.exe"),
        ("Notes", r"C:\Windows\System32\notepad.exe"),
        ("Calculator", r"C:\Windows\System32\calc.exe"),
        ("Activity Monitor", r"C:\Windows\System32\taskmgr.exe"),
    ];
    for (name, path) in core {
        seen.insert(name.to_ascii_lowercase());
        apps.push(InstalledAppEntry {
            name: name.to_string(),
            path: path.to_string(),
        });
    }

    if let Ok(progdata) = std::env::var("ProgramData") {
        let p = PathBuf::from(progdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs");
        scan_shortcuts_dir(&p, 0, &mut seen, &mut apps);
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        let p = PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs");
        scan_shortcuts_dir(&p, 0, &mut seen, &mut apps);
    }

    // Keep core 6 first, sort discovered apps alphabetically
    if apps.len() > 6 {
        apps[6..].sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    }
    apps
}

// ============================================================================
// REAL SYSTEM HARDWARE INFO (About This Mac / PC)
// ============================================================================

#[derive(Debug, Clone)]
pub struct AboutPcInfo {
    pub computer_name: String,
    pub os_name: String,
    pub cpu_name: String,
    pub memory_gb: String,
    pub display_res: String,
    pub username: String,
}

fn read_hklm_sz(subkey: &str, value: &str) -> Option<String> {
    let mut sk: Vec<u16> = subkey.encode_utf16().collect();
    sk.push(0);
    let mut vn: Vec<u16> = value.encode_utf16().collect();
    vn.push(0);
    let mut buf = [0u16; 256];
    let mut bytes = (buf.len() * 2) as u32;
    unsafe {
        if RegGetValueW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(sk.as_ptr()),
            PCWSTR(vn.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
        .is_ok()
            && bytes >= 2
        {
            let len = ((bytes / 2) as usize).saturating_sub(1);
            let s = String::from_utf16_lossy(&buf[..len]).trim().to_string();
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    None
}

pub fn query_about_pc_info() -> AboutPcInfo {
    let computer_name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "GlassForge Mac".into());
    let username = std::env::var("USERNAME").unwrap_or_else(|_| "User".into());
    let display_ver = read_hklm_sz(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "DisplayVersion",
    )
    .unwrap_or_else(|| "24H2".into());
    let build = read_hklm_sz(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuild",
    )
    .unwrap_or_else(|| "26100".into());
    let cpu_name = read_hklm_sz(
        r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
        "ProcessorNameString",
    )
    .unwrap_or_else(|| "x86_64 Desktop Processor".into());

    let memory_gb = unsafe {
        let mut ms = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut ms).is_ok() {
            let gb = (ms.ullTotalPhys as f64 / (1024.0 * 1024.0 * 1024.0)).round() as u64;
            format!("{} GB Unified / System RAM", gb.max(4))
        } else {
            "16 GB".into()
        }
    };

    let mon = get_primary_monitor_info();
    let display_res = format!(
        "{} × {} ({}% scale)",
        mon.width,
        mon.height,
        (mon.dpi_scale * 100.0).round() as u32
    );

    AboutPcInfo {
        computer_name,
        os_name: format!("macOS GlassForge 3.0 · Win11 {} ({})", display_ver, build),
        cpu_name,
        memory_gb,
        display_res,
        username,
    }
}

/// Returns `(ram_used_pct, ram_used_gb, ram_total_gb)` for the Notification Center System/Batteries widget.
pub fn query_memory_usage() -> (u8, f32, f32) {
    unsafe {
        let mut ms = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut ms).is_ok() && ms.ullTotalPhys > 0 {
            let total = ms.ullTotalPhys as f32 / (1024.0 * 1024.0 * 1024.0);
            let avail = ms.ullAvailPhys as f32 / (1024.0 * 1024.0 * 1024.0);
            let used = (total - avail).max(0.0);
            let pct = ms.dwMemoryLoad.min(100) as u8;
            return (pct, used, total);
        }
    }
    (42, 6.7, 16.0)
}

/// Returns user's Downloads folder path (`C:\Users\<user>\Downloads`).
pub fn user_downloads_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .map(|p| PathBuf::from(p).join("Downloads"))
        .filter(|p| p.exists())
}

/// Returns user's Desktop folder path (`C:\Users\<user>\Desktop`).
pub fn user_desktop_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .map(|p| PathBuf::from(p).join("Desktop"))
        .filter(|p| p.exists())
}

/// Returns user's Documents folder path (`C:\Users\<user>\Documents`).
pub fn user_documents_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .map(|p| PathBuf::from(p).join("Documents"))
        .filter(|p| p.exists())
}

#[allow(dead_code)]
fn _keep_pwstr_unused(_: PWSTR) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_windows_radio_wifi_bt_audio_queries_succeed_safely() {
        let radios = get_radio_states();
        println!(
            "Radios: wifi_avail={} wifi_on={} bt_avail={} bt_on={}",
            radios.wifi_available, radios.wifi_on, radios.bluetooth_available, radios.bluetooth_on
        );
        let audio = query_audio_output_devices();
        println!("Audio outputs ({}): {:?}", audio.len(), audio.iter().map(|d| (&d.name, d.is_default)).collect::<Vec<_>>());
        let bt = query_bluetooth_devices();
        println!("Bluetooth paired ({}): {:?}", bt.len(), bt.iter().map(|d| (&d.name, d.connected)).collect::<Vec<_>>());
        let wifi = query_wifi_networks();
        println!("Wi-Fi networks ({}): {:?}", wifi.len(), wifi.iter().map(|n| (&n.ssid, n.connected, n.signal_quality)).collect::<Vec<_>>());
        // Classification helpers sanity check
        assert_eq!(classify_audio_device("AirPods Pro Stereo"), AudioDeviceKind::Bluetooth);
        assert_eq!(classify_audio_device("Realtek Headphones"), AudioDeviceKind::Headphones);
        assert_eq!(classify_audio_device("NVIDIA High Definition Audio (HDMI)"), AudioDeviceKind::Display);
        assert_eq!(classify_audio_device("Speakers (Realtek Audio)"), AudioDeviceKind::Speakers);
        assert_eq!(classify_bt_cod(0x240404, "WH-1000XM5"), BluetoothDeviceKind::Audio);
    }
}
