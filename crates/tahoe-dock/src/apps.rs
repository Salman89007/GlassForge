use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use glassforge_common::graphics::extract_hicon_bgra;
use glassforge_common::taskbar::{get_window_title, is_normal_app_window};
use glassforge_common::GlassConfig;
use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::{BOOL, CloseHandle, HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Shell::{
    SHGetFileInfoW, ShellExecuteW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, EnumWindows, GetClassLongPtrW, GetForegroundWindow, GetWindowThreadProcessId,
    IsIconic, IsWindow, PostMessageW, SendMessageTimeoutW, SetForegroundWindow, ShowWindow,
    GCLP_HICON, GCLP_HICONSM, HICON, ICON_BIG, ICON_SMALL2, SMTO_ABORTIFHUNG, SW_MINIMIZE,
    SW_RESTORE, SW_SHOW, WM_CLOSE, WM_GETICON,
};

use crate::genie_anim::{animate_minimize_window, animate_restore_window};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockItemKind {
    PinnedApp,
    RunningApp,
    GlassForgeStudio,
    Trash,
}

#[derive(Debug, Clone)]
pub struct DockItem {
    pub id: String,
    pub label: String,
    pub launch_target: String,
    pub kind: DockItemKind,
    pub hwnd: Option<isize>,
    pub is_running: bool,
    pub icon_bgra: Option<Vec<u8>>,
    pub icon_size: u32,
    /// Fallback glyph kind for built-in pinned/special tiles if no HICON exists
    pub fallback_glyph: u8,
}

#[derive(Default)]
pub struct IconCache {
    by_key: HashMap<String, Option<Vec<u8>>>,
}

impl IconCache {
    pub fn get_or_extract(&mut self, key: &str, hwnd: Option<HWND>, exe_path: Option<&str>) -> Option<Vec<u8>> {
        if let Some(cached) = self.by_key.get(key) {
            return cached.clone();
        }
        let extracted = extract_app_icon(hwnd, exe_path, 48);
        self.by_key.insert(key.to_string(), extracted.clone());
        extracted
    }
}

fn extract_app_icon(hwnd: Option<HWND>, exe_path: Option<&str>, size: u32) -> Option<Vec<u8>> {
    // 1. Try active window HICON
    if let Some(h) = hwnd {
        unsafe {
            let mut result = 0usize;
            if SendMessageTimeoutW(
                h,
                WM_GETICON,
                WPARAM(ICON_BIG as usize),
                LPARAM(0),
                SMTO_ABORTIFHUNG,
                80,
                Some(&mut result),
            )
            .0 != 0
                && result != 0
            {
                if let Some(px) = extract_hicon_bgra(HICON(result as *mut _), size) {
                    return Some(px);
                }
            }

            let cls_icon = GetClassLongPtrW(h, GCLP_HICON);
            if cls_icon != 0 {
                if let Some(px) = extract_hicon_bgra(HICON(cls_icon as *mut _), size) {
                    return Some(px);
                }
            }

            let mut result_sm = 0usize;
            if SendMessageTimeoutW(
                h,
                WM_GETICON,
                WPARAM(ICON_SMALL2 as usize),
                LPARAM(0),
                SMTO_ABORTIFHUNG,
                60,
                Some(&mut result_sm),
            )
            .0 != 0
                && result_sm != 0
            {
                if let Some(px) = extract_hicon_bgra(HICON(result_sm as *mut _), size) {
                    return Some(px);
                }
            }

            let cls_sm = GetClassLongPtrW(h, GCLP_HICONSM);
            if cls_sm != 0 {
                if let Some(px) = extract_hicon_bgra(HICON(cls_sm as *mut _), size) {
                    return Some(px);
                }
            }
        }
    }

    // 2. Try SHGetFileInfoW on executable path
    if let Some(path) = exe_path {
        if !path.is_empty() && Path::new(path).exists() {
            let mut wide: Vec<u16> = path.encode_utf16().collect();
            wide.push(0);
            unsafe {
                let mut sfi = SHFILEINFOW::default();
                let res = SHGetFileInfoW(
                    PCWSTR(wide.as_ptr()),
                    windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(0),
                    Some(&mut sfi),
                    std::mem::size_of::<SHFILEINFOW>() as u32,
                    SHGFI_ICON | SHGFI_LARGEICON,
                );
                if res != 0 && !sfi.hIcon.is_invalid() {
                    let px = extract_hicon_bgra(sfi.hIcon, size);
                    let _ = DestroyIcon(sfi.hIcon);
                    if px.is_some() {
                        return px;
                    }
                }
            }
        }
    }
    None
}

struct RunningWin {
    hwnd: HWND,
    exe_path: String,
    exe_key: String,
    label: String,
}

fn query_exe_path(hwnd: HWND) -> Option<String> {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 || pid == GetCurrentProcessId() {
            return None;
        }
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return None;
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
        if ok && len > 0 {
            Some(String::from_utf16_lossy(&buf[..len as usize]))
        } else {
            None
        }
    }
}

unsafe extern "system" fn enum_dock_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<RunningWin>);
    if is_normal_app_window(hwnd, true) {
        if let Some(exe_path) = query_exe_path(hwnd) {
            let stem = Path::new(&exe_path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("App")
                .to_string();
            let exe_key = stem.to_ascii_lowercase();
            // Skip background host processes that occasionally expose hidden top-level frames
            if !matches!(
                exe_key.as_str(),
                "applicationframehost" | "textinputhost" | "searchhost" | "shellexperiencehost"
            ) {
                let title = get_window_title(hwnd);
                let label = friendly_label(&exe_key, &title);
                list.push(RunningWin {
                    hwnd,
                    exe_path,
                    exe_key,
                    label,
                });
            }
        }
    }
    BOOL(1)
}

fn friendly_label(exe_key: &str, title: &str) -> String {
    match exe_key {
        "explorer" => "Finder".to_string(),
        "msedge" => "Edge".to_string(),
        "chrome" => "Chrome".to_string(),
        "firefox" => "Firefox".to_string(),
        "brave" => "Brave".to_string(),
        "windowsterminal" | "wt" => "Terminal".to_string(),
        "powershell" | "pwsh" => "PowerShell".to_string(),
        "code" => "VS Code".to_string(),
        "notepad" => "Notepad".to_string(),
        "systemsettings" => "Settings".to_string(),
        "taskmgr" => "Activity Monitor".to_string(),
        "discord" => "Discord".to_string(),
        "spotify" => "Spotify".to_string(),
        _ => {
            if !title.is_empty() && title.len() <= 18 {
                title.to_string()
            } else {
                let mut c = exe_key.chars();
                match c.next() {
                    Some(first) => format!("{}{}", first.to_uppercase(), c.as_str()),
                    None => "App".to_string(),
                }
            }
        }
    }
}

fn resolve_first_existing(candidates: &[PathBuf]) -> Option<String> {
    candidates
        .iter()
        .find(|p| p.exists())
        .map(|p| p.to_string_lossy().to_string())
}

fn detect_browser_exe() -> (String, &'static str, String) {
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let candidates = [
        (
            PathBuf::from(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"),
            "Edge",
            "msedge",
        ),
        (
            PathBuf::from(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
            "Chrome",
            "chrome",
        ),
        (
            PathBuf::from(format!(r"{}\Programs\Opera\opera.exe", local)),
            "Browser",
            "opera",
        ),
    ];
    for (p, lbl, key) in candidates {
        if p.exists() {
            return (p.to_string_lossy().to_string(), lbl, key.to_string());
        }
    }
    ("msedge.exe".to_string(), "Browser", "msedge".to_string())
}

fn detect_vscode_exe() -> (String, &'static str, String) {
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let candidates = [
        PathBuf::from(format!(r"{}\Programs\Microsoft VS Code\Code.exe", local)),
        PathBuf::from(r"C:\Program Files\Microsoft VS Code\Code.exe"),
    ];
    if let Some(p) = resolve_first_existing(&candidates) {
        return (p, "Code", "code".to_string());
    }
    (
        r"C:\Windows\System32\notepad.exe".to_string(),
        "Notes",
        "notepad".to_string(),
    )
}

fn detect_terminal_exe() -> (String, &'static str, String) {
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let wt = PathBuf::from(format!(r"{}\Microsoft\WindowsApps\wt.exe", local));
    if wt.exists() {
        return (
            wt.to_string_lossy().to_string(),
            "Terminal",
            "windowsterminal".to_string(),
        );
    }
    (
        r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe".to_string(),
        "Terminal",
        "powershell".to_string(),
    )
}

/// Builds the ordered dock item list (Pinned + Live Running + GlassForge Studio + Trash).
pub fn build_dock_items(cache: &mut IconCache) -> Vec<DockItem> {
    let mut running_list = Vec::<RunningWin>::new();
    unsafe {
        let _ = EnumWindows(
            Some(enum_dock_windows_proc),
            LPARAM((&mut running_list as *mut Vec<RunningWin>) as isize),
        );
    }

    // Group first HWND by exe_key
    let mut running_by_key: HashMap<String, &RunningWin> = HashMap::new();
    for rw in &running_list {
        running_by_key.entry(rw.exe_key.clone()).or_insert(rw);
    }

    let (browser_exe, browser_lbl, browser_key) = detect_browser_exe();
    let (term_exe, term_lbl, term_key) = detect_terminal_exe();
    let (code_exe, code_lbl, code_key) = detect_vscode_exe();

    let pinned_specs: Vec<(String, String, String, u8)> = vec![
        (
            "explorer".to_string(),
            "Finder".to_string(),
            r"C:\Windows\explorer.exe".to_string(),
            1, // Folder
        ),
        (browser_key, browser_lbl.to_string(), browser_exe, 2), // Compass / Browser
        (term_key, term_lbl.to_string(), term_exe, 3),          // Terminal
        (code_key, code_lbl.to_string(), code_exe, 4),          // Code
        (
            "systemsettings".to_string(),
            "Settings".to_string(),
            "ms-settings:".to_string(),
            5, // Gear
        ),
    ];

    let mut items = Vec::with_capacity(14);
    let mut used_keys = HashSet::<String>::new();

    for (key, label, target, glyph) in pinned_specs {
        used_keys.insert(key.clone());
        let rw = running_by_key.get(&key).copied();
        let hwnd_opt = rw.map(|r| r.hwnd);
        let exe_for_icon = rw.map(|r| r.exe_path.as_str()).unwrap_or(target.as_str());
        let icon = cache.get_or_extract(&key, hwnd_opt, Some(exe_for_icon));
        items.push(DockItem {
            id: key,
            label,
            launch_target: target,
            kind: DockItemKind::PinnedApp,
            hwnd: hwnd_opt.map(|h| h.0 as isize),
            is_running: rw.is_some(),
            icon_bgra: icon,
            icon_size: 48,
            fallback_glyph: glyph,
        });
    }

    // Append up to 6 additional live running apps not already pinned
    let mut extra_count = 0usize;
    for rw in &running_list {
        if extra_count >= 6 {
            break;
        }
        if used_keys.contains(&rw.exe_key) {
            continue;
        }
        used_keys.insert(rw.exe_key.clone());
        let icon = cache.get_or_extract(&rw.exe_key, Some(rw.hwnd), Some(&rw.exe_path));
        items.push(DockItem {
            id: rw.exe_key.clone(),
            label: rw.label.clone(),
            launch_target: rw.exe_path.clone(),
            kind: DockItemKind::RunningApp,
            hwnd: Some(rw.hwnd.0 as isize),
            is_running: true,
            icon_bgra: icon,
            icon_size: 48,
            fallback_glyph: 0,
        });
        extra_count += 1;
    }

    // Right side after glass divider: GlassForge Studio + Trash
    items.push(DockItem {
        id: "glassforge_studio".to_string(),
        label: "GlassForge".to_string(),
        launch_target: String::new(),
        kind: DockItemKind::GlassForgeStudio,
        hwnd: None,
        is_running: true,
        icon_bgra: None,
        icon_size: 48,
        fallback_glyph: 6, // Layers emblem
    });

    items.push(DockItem {
        id: "recycle_bin".to_string(),
        label: "Trash".to_string(),
        launch_target: "shell:RecycleBinFolder".to_string(),
        kind: DockItemKind::Trash,
        hwnd: None,
        is_running: false,
        icon_bgra: None,
        icon_size: 48,
        fallback_glyph: 7, // Trash emblem
    });

    items
}

pub fn activate_or_launch_animated(
    item: &DockItem,
    dock_x: i32,
    dock_y: i32,
    cfg: GlassConfig,
) {
    if let Some(raw_hwnd) = item.hwnd {
        let hwnd = HWND(raw_hwnd as *mut _);
        unsafe {
            if IsWindow(hwnd).as_bool() {
                let animate = (cfg.dock_hook_mask & 0b0010) != 0;
                if IsIconic(hwnd).as_bool() {
                    if animate {
                        animate_restore_window(hwnd, dock_x, dock_y, cfg);
                    } else {
                        let _ = ShowWindow(hwnd, SW_RESTORE);
                        let _ = SetForegroundWindow(hwnd);
                    }
                } else if GetForegroundWindow() == hwnd {
                    if animate {
                        animate_minimize_window(hwnd, dock_x, dock_y, cfg, true);
                    } else {
                        let _ = ShowWindow(hwnd, SW_MINIMIZE);
                    }
                } else {
                    let _ = SetForegroundWindow(hwnd);
                }
                return;
            }
        }
    }

    if !item.launch_target.is_empty() {
        let mut wide: Vec<u16> = item.launch_target.encode_utf16().collect();
        wide.push(0);
        unsafe {
            let _ = ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), None, None, SW_SHOW);
        }
    }
}

#[allow(dead_code)]
pub fn activate_or_launch(item: &DockItem) {
    activate_or_launch_animated(item, 0, 0, GlassConfig::default());
}

pub fn close_item_window(item: &DockItem) {
    if let Some(raw_hwnd) = item.hwnd {
        let hwnd = HWND(raw_hwnd as *mut _);
        unsafe {
            if IsWindow(hwnd).as_bool() {
                let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
    }
}
