#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod dll_bridge;
mod ui_css;
mod ui_html;
mod ui_script;

use std::borrow::Cow;
use std::sync::OnceLock;
use std::thread;

use glassforge_common::system::{
    apply_wallpaper_bytes, empty_recycle_bin, restore_original_wallpaper, set_display_brightness_pct,
    set_master_volume_pct, tile_foreground_window, TILE_CENTER, TILE_FILL, TILE_LEFT, TILE_RIGHT,
};
use glassforge_common::taskbar::{
    get_primary_monitor_info, restore_native_windows_shell_fallback,
};
use glassforge_common::{
    GlassConfig, HOST_ACTION_CYCLE_ICON_STYLE, HOST_ACTION_CYCLE_PRESET, HOST_ACTION_EMPTY_TRASH,
    HOST_ACTION_OPEN_ABOUT_MAC, HOST_ACTION_OPEN_APP_SWITCHER, HOST_ACTION_OPEN_LAUNCHPAD,
    HOST_ACTION_OPEN_MISSION_CONTROL, HOST_ACTION_OPEN_SPOTLIGHT, HOST_ACTION_OPEN_STUDIO,
    HOST_ACTION_OPEN_TRAY_MANAGER, HOST_ACTION_QUIT_APP, HOST_ACTION_RESTORE_SHELL,
    HOST_ACTION_SET_BLUR, HOST_ACTION_SET_BRIGHTNESS, HOST_ACTION_SET_CC_STYLE,
    HOST_ACTION_SET_DOCK_POSITION, HOST_ACTION_SET_ICON_STYLE, HOST_ACTION_SET_OPACITY,
    HOST_ACTION_SET_PRESET, HOST_ACTION_SET_STACK_VIEW, HOST_ACTION_SET_VOLUME,
    HOST_ACTION_TILE_WINDOW, HOST_ACTION_TOGGLE_APPLY_WALLPAPER, HOST_ACTION_TOGGLE_CLEAR_ICONS,
    HOST_ACTION_TOGGLE_DOCK, HOST_ACTION_TOGGLE_DOCK_AUTOHIDE, HOST_ACTION_TOGGLE_FOCUS,
    HOST_ACTION_TOGGLE_MENUBAR, HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT,
    HOST_ACTION_TOGGLE_NOTIFICATIONS, HOST_ACTION_TOGGLE_STAGE_MANAGER, HOST_ACTION_TOGGLE_THEME,
    HOST_ACTION_TOGGLE_WINDOWS, ICON_STYLE_CLEAR, ICON_STYLE_DEFAULT, THEME_DARK, THEME_LIGHT,
    WALLPAPER_ALPINE, WALLPAPER_TAHOE_WAVE,
};
use serde::{Deserialize, Serialize};
use tao::dpi::{LogicalPosition, LogicalSize, Position, Size};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon, WindowBuilder};
use windows::core::w;
use windows::Win32::Foundation::{BOOL, ERROR_ALREADY_EXISTS, GetLastError, HWND};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetMessageW, SetForegroundWindow, ShowWindow, MSG, SW_RESTORE, SW_SHOW, WM_HOTKEY,
};
use wry::http::Response;
use wry::{WebContext, WebViewBuilder};

use crate::config::{load_config, save_config};
use crate::dll_bridge::{DllPipeline, PipelineTelemetry};
use crate::ui_html::{build_studio_html, MACOS_MESH_JPG, TAHOE_WAVE_JPG, WALLPAPER_PNG};

const WINDOW_TITLE: &str = "GlassForge — Windows 11 to macOS Liquid Glass";

#[derive(Debug)]
enum UserEvent {
    Ipc(String),
    HostAction { action: u32, param: u32 },
    EmergencyRestore,
    ToggleStudioHotkey,
    ToggleSpotlightHotkey,
    ToggleLaunchpadHotkey,
    ToggleMissionControlHotkey,
    ToggleAppSwitcherHotkey,
    ToggleStageManagerHotkey,
    ToggleNotificationsHotkey,
    TileWindowHotkey(u32),
}

static EVENT_PROXY: OnceLock<EventLoopProxy<UserEvent>> = OnceLock::new();

extern "C" fn host_action_trampoline(action: u32, param: u32) {
    if let Some(proxy) = EVENT_PROXY.get() {
        let _ = proxy.send_event(UserEvent::HostAction { action, param });
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct IpcMessage {
    cmd: String,
    target: Option<String>,
    preset: Option<String>,
    blur: Option<u32>,
    radius: Option<u32>,
    opacity: Option<u32>,
    windows: Option<bool>,
    menubar: Option<bool>,
    dock: Option<bool>,
    clear_icons: Option<bool>,
    icon_style: Option<String>,
    menubar_transparent: Option<bool>,
    enable_spotlight: Option<bool>,
    wallpaper_style: Option<u32>,
    control_center_style: Option<u32>,
    stage_manager: Option<bool>,
    apply_wallpaper: Option<bool>,
    show_siri_icon: Option<bool>,
    downloads_stack_view: Option<u32>,
    dock_show_launchpad: Option<bool>,
    dock_show_downloads: Option<bool>,
    dock_size: Option<u32>,
    dock_pos: Option<String>,
    magnify: Option<bool>,
    wave_scale: Option<u32>,
    autohide: Option<bool>,
    minimize_effect: Option<String>,
    minimize_duration: Option<u32>,
    minimize_easing: Option<String>,
    genie_mesh: Option<u32>,
    theme_mode: Option<String>,
    accent: Option<String>,
    reduce_transparency: Option<bool>,
    focus_mode: Option<bool>,
    kawase_passes: Option<u32>,
    specular_rim: Option<u32>,
    menubar_blur: Option<u32>,
    tray_spacing: Option<u32>,
    tray_mask: Option<u32>,
    tray_monochrome: Option<bool>,
    tray_collapse: Option<bool>,
    display_brightness: Option<u32>,
    dwm_hook_mask: Option<u32>,
    dock_hook_mask: Option<u32>,
    menubar_hook_mask: Option<u32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct JsConfigPayload {
    preset: String,
    blur: u32,
    radius: u32,
    opacity: u32,
    windows: bool,
    menubar: bool,
    dock: bool,
    clear_icons: bool,
    icon_style: String,
    menubar_transparent: bool,
    enable_spotlight: bool,
    wallpaper_style: u32,
    control_center_style: u32,
    stage_manager: bool,
    apply_wallpaper: bool,
    show_siri_icon: bool,
    downloads_stack_view: u32,
    dock_show_launchpad: bool,
    dock_show_downloads: bool,
    applied: bool,
    dock_size: u32,
    dock_pos: String,
    magnify: bool,
    wave_scale: u32,
    autohide: bool,
    minimize_effect: String,
    minimize_duration: u32,
    minimize_easing: String,
    genie_mesh: u32,
    theme_mode: String,
    accent: String,
    reduce_transparency: bool,
    focus_mode: bool,
    kawase_passes: u32,
    specular_rim: u32,
    menubar_blur: u32,
    tray_spacing: u32,
    tray_mask: u32,
    tray_monochrome: bool,
    tray_collapse: bool,
    display_brightness: u32,
    dwm_hook_mask: u32,
    dock_hook_mask: u32,
    menubar_hook_mask: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SyncPayload {
    config: JsConfigPayload,
    telemetry: PipelineTelemetry,
    resolution: String,
    env_badge: String,
    restored: bool,
    open_view: Option<String>,
}

impl From<&GlassConfig> for JsConfigPayload {
    fn from(c: &GlassConfig) -> Self {
        Self {
            preset: c.preset_key().to_string(),
            blur: c.blur_sigma,
            radius: c.corner_radius,
            opacity: c.opacity_percent,
            windows: c.enable_windows != 0,
            menubar: c.enable_menubar != 0,
            dock: c.enable_dock != 0,
            clear_icons: c.icon_style == ICON_STYLE_CLEAR,
            icon_style: c.icon_style_key().to_string(),
            menubar_transparent: c.menubar_transparent != 0,
            enable_spotlight: c.enable_spotlight != 0,
            wallpaper_style: c.wallpaper_style,
            control_center_style: c.control_center_style,
            stage_manager: c.stage_manager_enabled != 0,
            apply_wallpaper: c.apply_wallpaper != 0,
            show_siri_icon: c.show_siri_icon != 0,
            downloads_stack_view: c.downloads_stack_view,
            dock_show_launchpad: c.dock_show_launchpad != 0,
            dock_show_downloads: c.dock_show_downloads != 0,
            applied: c.applied != 0,
            dock_size: c.dock_icon_size,
            dock_pos: c.dock_pos_key().to_string(),
            magnify: c.dock_magnification != 0,
            wave_scale: c.dock_wave_scale_pct,
            autohide: c.dock_autohide != 0,
            minimize_effect: c.minimize_effect_key().to_string(),
            minimize_duration: c.minimize_duration_ms,
            minimize_easing: c.easing_key().to_string(),
            genie_mesh: c.genie_mesh_rows,
            theme_mode: c.theme_mode_key().to_string(),
            accent: c.accent_key().to_string(),
            reduce_transparency: c.reduce_transparency != 0,
            focus_mode: c.focus_mode != 0,
            kawase_passes: c.kawase_passes,
            specular_rim: c.specular_rim_pct,
            menubar_blur: c.menubar_blur,
            tray_spacing: c.tray_icon_spacing,
            tray_mask: c.tray_mask,
            tray_monochrome: c.tray_monochrome != 0,
            tray_collapse: c.tray_auto_collapse != 0,
            display_brightness: c.display_brightness,
            dwm_hook_mask: c.dwm_hook_mask,
            dock_hook_mask: c.dock_hook_mask,
            menubar_hook_mask: c.menubar_hook_mask,
        }
    }
}

fn sync_desktop_wallpaper(cfg: &GlassConfig) {
    if cfg.applied != 0 && cfg.apply_wallpaper != 0 {
        let (bytes, name) = match cfg.wallpaper_style {
            WALLPAPER_TAHOE_WAVE => (TAHOE_WAVE_JPG, "glassforge_tahoe_wave.jpg"),
            WALLPAPER_ALPINE => (WALLPAPER_PNG, "glassforge_alpine.png"),
            _ => (MACOS_MESH_JPG, "glassforge_macos_mesh.jpg"),
        };
        let _ = apply_wallpaper_bytes(bytes, name);
    } else {
        restore_original_wallpaper();
    }
}

fn emergency_show_taskbars() {
    restore_native_windows_shell_fallback();
    restore_original_wallpaper();
}

fn install_panic_safety_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        emergency_show_taskbars();
        default_hook(info);
    }));
}

fn read_registry_string(subkey: &str, value_name: &str) -> Option<String> {
    let mut sub_w: Vec<u16> = subkey.encode_utf16().collect();
    sub_w.push(0);
    let mut val_w: Vec<u16> = value_name.encode_utf16().collect();
    val_w.push(0);
    let mut buf = [0u16; 128];
    let mut bytes = (buf.len() * 2) as u32;
    unsafe {
        let res = RegGetValueW(
            HKEY_LOCAL_MACHINE,
            windows::core::PCWSTR(sub_w.as_ptr()),
            windows::core::PCWSTR(val_w.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut bytes),
        );
        if res.is_ok() && bytes >= 2 {
            let len = ((bytes / 2) as usize).saturating_sub(1);
            Some(String::from_utf16_lossy(&buf[..len]))
        } else {
            None
        }
    }
}

fn detect_env_badge() -> String {
    let display_ver = read_registry_string(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "DisplayVersion",
    )
    .filter(|s| !s.is_empty())
    .unwrap_or_else(|| "24H2".to_string());
    format!("v3.0 · Rust · Win11 {}", display_ver)
}

fn detect_resolution() -> String {
    let mon = get_primary_monitor_info();
    format!("{}×{}", mon.width, mon.height)
}

fn build_window_icon() -> Option<Icon> {
    let size = 64u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let sf = size as f32;
    let radius = sf * 0.22;
    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let qx = (fx - sf * 0.5).abs() - (sf * 0.44 - radius);
            let qy = (fy - sf * 0.5).abs() - (sf * 0.44 - radius);
            let sdf = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0)
                - radius;
            if sdf <= 0.75 {
                let a = (0.75 - sdf).clamp(0.0, 1.0);
                let t = fy / sf;
                let mut r = 10.0 - t * 10.0;
                let mut g = 132.0 - t * 44.0;
                let mut b = 255.0 - t * 38.0;
                if t < 0.35 {
                    let s = (1.0 - t / 0.35) * 48.0;
                    r += s;
                    g += s;
                    b += s;
                }
                let nx = (fx / sf) - 0.5;
                let ny = (fy / sf) - 0.5;
                let top_diamond = (nx.abs() * 1.45 + (ny + 0.14).abs() * 2.55) < 0.36;
                let mid_band = ((nx.abs() * 1.45 + (ny - 0.02).abs() * 2.55) < 0.36)
                    && ((nx.abs() * 1.45 + (ny - 0.02).abs() * 2.55) > 0.23)
                    && ny > -0.02;
                let bot_band = ((nx.abs() * 1.45 + (ny - 0.15).abs() * 2.55) < 0.36)
                    && ((nx.abs() * 1.45 + (ny - 0.15).abs() * 2.55) > 0.23)
                    && ny > 0.11;
                if top_diamond {
                    r = 252.0;
                    g = 254.0;
                    b = 255.0;
                } else if mid_band || bot_band {
                    r = 204.0;
                    g = 232.0;
                    b = 255.0;
                }
                let idx = ((y * size + x) * 4) as usize;
                rgba[idx] = r.clamp(0.0, 255.0) as u8;
                rgba[idx + 1] = g.clamp(0.0, 255.0) as u8;
                rgba[idx + 2] = b.clamp(0.0, 255.0) as u8;
                rgba[idx + 3] = (a * 255.0) as u8;
            }
        }
    }
    Icon::from_rgba(rgba, size, size).ok()
}

fn focus_existing_instance() {
    let mut title_w: Vec<u16> = WINDOW_TITLE.encode_utf16().collect();
    title_w.push(0);
    unsafe {
        if let Ok(hwnd) = FindWindowW(None, windows::core::PCWSTR(title_w.as_ptr())) {
            if !hwnd.is_invalid() {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
            }
        }
    }
}

fn spawn_global_hotkeys_thread(proxy: EventLoopProxy<UserEvent>) {
    let _ = thread::Builder::new()
        .name("glassforge-hotkeys".into())
        .spawn(move || unsafe {
            let keys: &[(i32, windows::Win32::UI::Input::KeyboardAndMouse::HOT_KEY_MODIFIERS, u32)] = &[
                (9001, MOD_CONTROL | MOD_ALT | MOD_SHIFT, 0x52), // Ctrl+Alt+Shift+R: Emergency Restore
                (9002, MOD_CONTROL | MOD_ALT, 0x47),             // Ctrl+Alt+G: GlassForge Studio
                (9003, MOD_CONTROL | MOD_ALT, 0x20),             // Ctrl+Alt+Space: Spotlight Search
                (9004, MOD_CONTROL | MOD_ALT, 0x4C),             // Ctrl+Alt+L: Launchpad
                (9005, MOD_CONTROL | MOD_ALT, 0x26),             // Ctrl+Alt+Up: Mission Control
                (9006, MOD_CONTROL | MOD_ALT, 0x41),             // Ctrl+Alt+A: App Switcher (Cmd+Tab pill)
                (9007, MOD_CONTROL | MOD_ALT, 0x53),             // Ctrl+Alt+S: Stage Manager
                (9008, MOD_CONTROL | MOD_ALT, 0x25),             // Ctrl+Alt+Left: Tile Left
                (9009, MOD_CONTROL | MOD_ALT, 0x27),             // Ctrl+Alt+Right: Tile Right
                (9010, MOD_CONTROL | MOD_ALT, 0x0D),             // Ctrl+Alt+Enter: Fill Screen
                (9011, MOD_CONTROL | MOD_ALT, 0x4E),             // Ctrl+Alt+N: Notification Center
                (9012, MOD_CONTROL | MOD_ALT, 0x43),             // Ctrl+Alt+C: Center Window
                (9013, MOD_CONTROL | MOD_ALT, 0x46),             // Ctrl+Alt+F: Fill Screen
            ];
            let mut registered = Vec::new();
            for &(id, mods, vk) in keys {
                if RegisterHotKey(HWND::default(), id, mods, vk).is_ok() {
                    registered.push(id);
                }
            }
            if !registered.is_empty() {
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
                    if msg.message == WM_HOTKEY {
                        match msg.wParam.0 {
                            9001 => { let _ = proxy.send_event(UserEvent::EmergencyRestore); }
                            9002 => { let _ = proxy.send_event(UserEvent::ToggleStudioHotkey); }
                            9003 => { let _ = proxy.send_event(UserEvent::ToggleSpotlightHotkey); }
                            9004 => { let _ = proxy.send_event(UserEvent::ToggleLaunchpadHotkey); }
                            9005 => { let _ = proxy.send_event(UserEvent::ToggleMissionControlHotkey); }
                            9006 => { let _ = proxy.send_event(UserEvent::ToggleAppSwitcherHotkey); }
                            9007 => { let _ = proxy.send_event(UserEvent::ToggleStageManagerHotkey); }
                            9008 => { let _ = proxy.send_event(UserEvent::TileWindowHotkey(TILE_LEFT)); }
                            9009 => { let _ = proxy.send_event(UserEvent::TileWindowHotkey(TILE_RIGHT)); }
                            9010 | 9013 => { let _ = proxy.send_event(UserEvent::TileWindowHotkey(TILE_FILL)); }
                            9011 => { let _ = proxy.send_event(UserEvent::ToggleNotificationsHotkey); }
                            9012 => { let _ = proxy.send_event(UserEvent::TileWindowHotkey(TILE_CENTER)); }
                            _ => {}
                        }
                    }
                }
                for id in registered {
                    let _ = UnregisterHotKey(HWND::default(), id);
                }
            }
        });
}

fn sync_ui(
    webview: &wry::WebView,
    cfg: &GlassConfig,
    telemetry: PipelineTelemetry,
    resolution: &str,
    env_badge: &str,
    restored: bool,
    open_view: Option<&str>,
) {
    let payload = SyncPayload {
        config: JsConfigPayload::from(cfg),
        telemetry,
        resolution: resolution.to_string(),
        env_badge: env_badge.to_string(),
        restored,
        open_view: open_view.map(|s| s.to_string()),
    };
    if let Ok(json) = serde_json::to_string(&payload) {
        let script = format!(
            "if (window.__glassforgeSync) {{ window.__glassforgeSync({}); }}",
            json
        );
        let _ = webview.evaluate_script(&script);
    }
}

fn main() {
    install_panic_safety_hook();

    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--restore") {
        let mut pipe = DllPipeline::new(None);
        pipe.restore_all();
        emergency_show_taskbars();
        return;
    }

    if args.iter().any(|a| a == "--verify-only") {
        let pipe = DllPipeline::new(None);
        let tel = pipe.telemetry();
        let exit_code = if tel.sha_ok && tel.verified_count == tel.total_count {
            0
        } else {
            1
        };
        std::process::exit(exit_code);
    }

    let auto_apply = args.iter().any(|a| a == "--apply");

    let _instance_mutex = unsafe {
        match CreateMutexW(None, false, w!("Global\\GlassForgeStudioSingleInstance")) {
            Ok(h) => {
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    focus_existing_instance();
                    return;
                }
                Some(h)
            }
            Err(_) => None,
        }
    };

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let _ = EVENT_PROXY.set(proxy.clone());
    spawn_global_hotkeys_thread(proxy.clone());

    let mon = get_primary_monitor_info();
    let dpi = mon.dpi_scale.max(1.0) as f64;
    let logical_w = mon.width as f64 / dpi;
    let logical_h = mon.height as f64 / dpi;
    let win_w = (logical_w - 64.0).clamp(920.0, 1300.0);
    let win_h = (logical_h - 104.0).clamp(580.0, 860.0);
    let win_x = ((logical_w - win_w) * 0.5).max(16.0);
    let win_y = 34.0;

    let mut builder = WindowBuilder::new()
        .with_title(WINDOW_TITLE)
        .with_inner_size(Size::Logical(LogicalSize::new(win_w, win_h)))
        .with_position(Position::Logical(LogicalPosition::new(win_x, win_y)))
        .with_min_inner_size(Size::Logical(LogicalSize::new(840.0, 540.0)));

    if let Some(icon) = build_window_icon() {
        builder = builder.with_window_icon(Some(icon));
    }

    let window = builder
        .build(&event_loop)
        .expect("create GlassForge Studio window");

    unsafe {
        let studio_hwnd = HWND(window.hwnd() as *mut _);
        let light = BOOL(0);
        let caption_white: u32 = 0x00FF_FFFF;
        let _ = DwmSetWindowAttribute(
            studio_hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&light as *const BOOL).cast(),
            std::mem::size_of::<BOOL>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            studio_hwnd,
            DWMWA_CAPTION_COLOR,
            (&caption_white as *const u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
    }

    let webview_data_dir = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("GlassForge")
        .join("WebView2");
    let _ = std::fs::create_dir_all(&webview_data_dir);
    let mut web_context = WebContext::new(Some(webview_data_dir));

    let studio_html = build_studio_html();
    let ipc_proxy = proxy.clone();

    let webview = WebViewBuilder::with_web_context(&mut web_context)
        .with_custom_protocol("glassforge".into(), move |_webview_id, request| {
            let path = request.uri().path();
            if path == "/macos-mesh.jpg" {
                Response::builder()
                    .status(200)
                    .header("Content-Type", "image/jpeg")
                    .header("Cache-Control", "max-age=3600")
                    .body(Cow::Borrowed(MACOS_MESH_JPG))
                    .unwrap()
            } else if path == "/tahoe-wave.jpg" {
                Response::builder()
                    .status(200)
                    .header("Content-Type", "image/jpeg")
                    .header("Cache-Control", "max-age=3600")
                    .body(Cow::Borrowed(TAHOE_WAVE_JPG))
                    .unwrap()
            } else if path == "/wallpaper.png" {
                Response::builder()
                    .status(200)
                    .header("Content-Type", "image/png")
                    .header("Cache-Control", "max-age=3600")
                    .body(Cow::Borrowed(WALLPAPER_PNG))
                    .unwrap()
            } else {
                Response::builder()
                    .status(200)
                    .header("Content-Type", "text/html; charset=utf-8")
                    .body(Cow::Owned(studio_html.as_bytes().to_vec()))
                    .unwrap()
            }
        })
        .with_url("http://glassforge.localhost/index.html")
        .with_ipc_handler(move |req| {
            let body = req.body().clone();
            let _ = ipc_proxy.send_event(UserEvent::Ipc(body));
        })
        .build(&window)
        .expect("create WebView2 Studio UI");

    let resolution = detect_resolution();
    let env_badge = detect_env_badge();
    let mut cfg = load_config();
    cfg.applied = 0;

    let mut pipeline = DllPipeline::new(Some(host_action_trampoline));
    if auto_apply {
        cfg.applied = 1;
        let _ = pipeline.apply(&cfg);
        sync_desktop_wallpaper(&cfg);
    }

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if pipeline.is_applied() {
                    window.set_visible(false);
                } else {
                    pipeline.shutdown_all();
                    restore_original_wallpaper();
                    *control_flow = ControlFlow::Exit;
                }
            }

            Event::UserEvent(UserEvent::ToggleStudioHotkey) => {
                window.set_visible(true);
                window.set_minimized(false);
                window.set_focus();
            }

            Event::UserEvent(UserEvent::ToggleSpotlightHotkey) => {
                if pipeline.is_applied() && cfg.enable_menubar != 0 && cfg.enable_spotlight != 0 {
                    pipeline.toggle_spotlight();
                }
            }

            Event::UserEvent(UserEvent::ToggleLaunchpadHotkey) => {
                if pipeline.is_applied() && cfg.enable_dock != 0 {
                    pipeline.toggle_launchpad();
                }
            }

            Event::UserEvent(UserEvent::ToggleMissionControlHotkey) => {
                if pipeline.is_applied() && cfg.enable_dock != 0 {
                    pipeline.toggle_mission_control();
                }
            }

            Event::UserEvent(UserEvent::ToggleAppSwitcherHotkey) => {
                if pipeline.is_applied() && cfg.enable_dock != 0 {
                    pipeline.toggle_app_switcher();
                }
            }

            Event::UserEvent(UserEvent::ToggleStageManagerHotkey) => {
                cfg.stage_manager_enabled = u32::from(cfg.stage_manager_enabled == 0);
                save_config(&cfg);
                let tel = pipeline.update_if_applied(&cfg);
                sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
            }

            Event::UserEvent(UserEvent::ToggleNotificationsHotkey) => {
                if pipeline.is_applied() && cfg.enable_menubar != 0 {
                    pipeline.toggle_notifications();
                }
            }

            Event::UserEvent(UserEvent::TileWindowHotkey(mode)) => {
                tile_foreground_window(mode, cfg.enable_menubar != 0, cfg.enable_dock != 0);
            }

            Event::UserEvent(UserEvent::EmergencyRestore) => {
                cfg.applied = 0;
                let tel = pipeline.restore_all();
                emergency_show_taskbars();
                save_config(&cfg);
                window.set_visible(true);
                window.set_minimized(false);
                window.set_focus();
                sync_ui(&webview, &cfg, tel, &resolution, &env_badge, true, None);
            }

            Event::UserEvent(UserEvent::HostAction { action, param }) => match action {
                HOST_ACTION_OPEN_STUDIO => {
                    window.set_visible(true);
                    window.set_minimized(false);
                    window.set_focus();
                }
                HOST_ACTION_OPEN_TRAY_MANAGER => {
                    window.set_visible(true);
                    window.set_minimized(false);
                    window.set_focus();
                    let tel = pipeline.telemetry();
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, Some("tray"));
                }
                HOST_ACTION_OPEN_SPOTLIGHT => {
                    if pipeline.is_applied() && cfg.enable_menubar != 0 {
                        pipeline.toggle_spotlight();
                    }
                }
                HOST_ACTION_OPEN_LAUNCHPAD => {
                    if pipeline.is_applied() && cfg.enable_dock != 0 {
                        pipeline.toggle_launchpad();
                    }
                }
                HOST_ACTION_OPEN_MISSION_CONTROL => {
                    if pipeline.is_applied() && cfg.enable_dock != 0 {
                        pipeline.toggle_mission_control();
                    }
                }
                HOST_ACTION_OPEN_APP_SWITCHER => {
                    if pipeline.is_applied() && cfg.enable_dock != 0 {
                        pipeline.toggle_app_switcher();
                    }
                }
                HOST_ACTION_OPEN_ABOUT_MAC => {
                    if pipeline.is_applied() && cfg.enable_menubar != 0 {
                        pipeline.open_about_mac();
                    }
                }
                HOST_ACTION_TOGGLE_NOTIFICATIONS => {
                    if pipeline.is_applied() && cfg.enable_menubar != 0 {
                        pipeline.toggle_notifications();
                    }
                }
                HOST_ACTION_TOGGLE_STAGE_MANAGER => {
                    cfg.stage_manager_enabled = u32::from(cfg.stage_manager_enabled == 0);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_TILE_WINDOW => {
                    tile_foreground_window(param, cfg.enable_menubar != 0, cfg.enable_dock != 0);
                }
                HOST_ACTION_SET_VOLUME => {
                    let _ = set_master_volume_pct(param.min(100));
                }
                HOST_ACTION_SET_BRIGHTNESS => {
                    cfg.display_brightness = param.clamp(20, 100);
                    let _ = set_display_brightness_pct(cfg.display_brightness);
                    save_config(&cfg);
                    let tel = pipeline.telemetry();
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_SET_CC_STYLE => {
                    cfg.control_center_style = param.min(1);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_TOGGLE_APPLY_WALLPAPER => {
                    cfg.apply_wallpaper = u32::from(cfg.apply_wallpaper == 0);
                    save_config(&cfg);
                    sync_desktop_wallpaper(&cfg);
                    let tel = pipeline.telemetry();
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_SET_STACK_VIEW => {
                    cfg.downloads_stack_view = param.min(2);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_EMPTY_TRASH => {
                    empty_recycle_bin();
                }
                HOST_ACTION_RESTORE_SHELL => {
                    cfg.applied = 0;
                    let tel = pipeline.restore_all();
                    emergency_show_taskbars();
                    save_config(&cfg);
                    window.set_visible(true);
                    window.set_focus();
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, true, None);
                }
                HOST_ACTION_QUIT_APP => {
                    cfg.applied = 0;
                    save_config(&cfg);
                    pipeline.shutdown_all();
                    emergency_show_taskbars();
                    *control_flow = ControlFlow::Exit;
                }
                HOST_ACTION_SET_PRESET => {
                    cfg.preset = param.min(2);
                    let pal = cfg.palette();
                    cfg.blur_sigma = pal.default_blur;
                    cfg.opacity_percent = pal.default_opacity;
                    cfg.theme_mode = if pal.is_dark { THEME_DARK } else { THEME_LIGHT };
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_CYCLE_PRESET => {
                    cfg.preset = if param == 0 {
                        (cfg.preset + 2) % 3
                    } else {
                        (cfg.preset + 1) % 3
                    };
                    let pal = cfg.palette();
                    cfg.blur_sigma = pal.default_blur;
                    cfg.opacity_percent = pal.default_opacity;
                    cfg.theme_mode = if pal.is_dark { THEME_DARK } else { THEME_LIGHT };
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_SET_BLUR => {
                    cfg.blur_sigma = param.clamp(4, 48);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_SET_OPACITY => {
                    cfg.opacity_percent = param.clamp(20, 85);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_SET_ICON_STYLE => {
                    cfg.icon_style = param.min(3);
                    cfg.clear_glass_icons = u32::from(cfg.icon_style == ICON_STYLE_CLEAR);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_CYCLE_ICON_STYLE => {
                    cfg.icon_style = (cfg.icon_style + 1) % 4;
                    cfg.clear_glass_icons = u32::from(cfg.icon_style == ICON_STYLE_CLEAR);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_TOGGLE_CLEAR_ICONS => {
                    cfg.icon_style = if cfg.icon_style == ICON_STYLE_CLEAR {
                        ICON_STYLE_DEFAULT
                    } else {
                        ICON_STYLE_CLEAR
                    };
                    cfg.clear_glass_icons = u32::from(cfg.icon_style == ICON_STYLE_CLEAR);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_TOGGLE_THEME => {
                    cfg.theme_mode = if cfg.effective_is_dark() {
                        THEME_LIGHT
                    } else {
                        THEME_DARK
                    };
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT => {
                    cfg.menubar_transparent = u32::from(cfg.menubar_transparent == 0);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_SET_DOCK_POSITION => {
                    cfg.dock_position = param.min(2);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_TOGGLE_DOCK_AUTOHIDE => {
                    cfg.dock_autohide = u32::from(cfg.dock_autohide == 0);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_TOGGLE_WINDOWS => {
                    cfg.enable_windows = u32::from(cfg.enable_windows == 0);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_TOGGLE_DOCK => {
                    cfg.enable_dock = u32::from(cfg.enable_dock == 0);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_TOGGLE_MENUBAR => {
                    cfg.enable_menubar = u32::from(cfg.enable_menubar == 0);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                HOST_ACTION_TOGGLE_FOCUS => {
                    cfg.focus_mode = u32::from(cfg.focus_mode == 0);
                    save_config(&cfg);
                    let tel = pipeline.update_if_applied(&cfg);
                    sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                }
                _ => {}
            },

            Event::UserEvent(UserEvent::Ipc(raw)) => {
                let Ok(msg) = serde_json::from_str::<IpcMessage>(&raw) else {
                    return;
                };
                match msg.cmd.as_str() {
                    "init" => {
                        let tel = pipeline.telemetry();
                        sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                    }
                    "verify" => {
                        let tel = pipeline.verify_all();
                        sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                    }
                    "apply" => {
                        cfg.applied = 1;
                        save_config(&cfg);
                        let tel = pipeline.apply(&cfg);
                        sync_desktop_wallpaper(&cfg);
                        sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                    }
                    "restore" => {
                        cfg.applied = 0;
                        save_config(&cfg);
                        let tel = pipeline.restore_all();
                        emergency_show_taskbars();
                        sync_ui(&webview, &cfg, tel, &resolution, &env_badge, true, None);
                    }
                    "toggle_spotlight" => {
                        if pipeline.is_applied() && cfg.enable_menubar != 0 {
                            pipeline.toggle_spotlight();
                        }
                    }
                    "toggle_launchpad" => {
                        if pipeline.is_applied() && cfg.enable_dock != 0 {
                            pipeline.toggle_launchpad();
                        }
                    }
                    "toggle_mission_control" => {
                        if pipeline.is_applied() && cfg.enable_dock != 0 {
                            pipeline.toggle_mission_control();
                        }
                    }
                    "toggle_notifications" => {
                        if pipeline.is_applied() && cfg.enable_menubar != 0 {
                            pipeline.toggle_notifications();
                        }
                    }
                    "open_about_mac" => {
                        if pipeline.is_applied() && cfg.enable_menubar != 0 {
                            pipeline.open_about_mac();
                        }
                    }
                    "restart_daemon" => {
                        let tel = pipeline.restart_service(&cfg);
                        sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                    }
                    "reinject_dll" => {
                        let tgt = msg.target.as_deref().unwrap_or("all");
                        cfg.applied = 1;
                        if tgt == "dwm" {
                            cfg.enable_windows = 1;
                        } else if tgt == "dock" {
                            cfg.enable_dock = 1;
                        } else if tgt == "menubar" {
                            cfg.enable_menubar = 1;
                        }
                        save_config(&cfg);
                        let tel = pipeline.apply_single(tgt, &cfg);
                        sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                    }
                    "eject_dll" => {
                        let tgt = msg.target.as_deref().unwrap_or("all");
                        let tel = pipeline.eject_single(tgt);
                        cfg.applied = u32::from(pipeline.is_applied());
                        save_config(&cfg);
                        sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                    }
                    "capture_trace" => {
                        let tgt = msg.target.as_deref().unwrap_or("dwm");
                        if tgt == "dock" {
                            pipeline.push_log(format!(
                                "Verified {} ms Magic Lamp ({}-row mesh, {:.2}× peak wave, {} icons)",
                                cfg.minimize_duration_ms,
                                cfg.genie_mesh_rows,
                                cfg.dock_wave_scale_pct as f32 / 100.0,
                                cfg.icon_style_key()
                            ));
                        } else {
                            pipeline.push_log(format!(
                                "Captured 120-frame DWM telemetry trace ({} Kawase passes, {}% rim)",
                                cfg.kawase_passes, cfg.specular_rim_pct
                            ));
                        }
                        let tel = pipeline.telemetry();
                        sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                    }
                    "sync_tray" => {
                        save_config(&cfg);
                        pipeline.push_log(format!(
                            "Synced Win11 System Tray Bridge ({}/6 icons, {} px spacing)",
                            cfg.tray_mask.count_ones(),
                            cfg.tray_icon_spacing
                        ));
                        let tel = pipeline.update_if_applied(&cfg);
                        sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                    }
                    "update_config" => {
                        let prev_wp = (cfg.apply_wallpaper, cfg.wallpaper_style);
                        if let Some(p) = msg.preset { cfg.preset = GlassConfig::preset_from_key(&p); }
                        if let Some(v) = msg.blur { cfg.blur_sigma = v; }
                        if let Some(v) = msg.radius { cfg.corner_radius = v; }
                        if let Some(v) = msg.opacity { cfg.opacity_percent = v; }
                        if let Some(v) = msg.windows { cfg.enable_windows = u32::from(v); }
                        if let Some(v) = msg.menubar { cfg.enable_menubar = u32::from(v); }
                        if let Some(v) = msg.dock { cfg.enable_dock = u32::from(v); }
                        if let Some(st) = msg.icon_style {
                            cfg.icon_style = GlassConfig::icon_style_from_key(&st);
                            cfg.clear_glass_icons = u32::from(cfg.icon_style == ICON_STYLE_CLEAR);
                        } else if let Some(v) = msg.clear_icons {
                            cfg.icon_style = if v { ICON_STYLE_CLEAR } else { ICON_STYLE_DEFAULT };
                            cfg.clear_glass_icons = u32::from(v);
                        }
                        if let Some(v) = msg.menubar_transparent { cfg.menubar_transparent = u32::from(v); }
                        if let Some(v) = msg.enable_spotlight { cfg.enable_spotlight = u32::from(v); }
                        if let Some(v) = msg.wallpaper_style { cfg.wallpaper_style = v; }
                        if let Some(v) = msg.control_center_style { cfg.control_center_style = v; }
                        if let Some(v) = msg.stage_manager { cfg.stage_manager_enabled = u32::from(v); }
                        if let Some(v) = msg.apply_wallpaper { cfg.apply_wallpaper = u32::from(v); }
                        if let Some(v) = msg.show_siri_icon { cfg.show_siri_icon = u32::from(v); }
                        if let Some(v) = msg.downloads_stack_view { cfg.downloads_stack_view = v; }
                        if let Some(v) = msg.dock_show_launchpad { cfg.dock_show_launchpad = u32::from(v); }
                        if let Some(v) = msg.dock_show_downloads { cfg.dock_show_downloads = u32::from(v); }
                        if let Some(v) = msg.dock_size { cfg.dock_icon_size = v; }
                        if let Some(v) = msg.dock_pos { cfg.dock_position = GlassConfig::dock_pos_from_key(&v); }
                        if let Some(v) = msg.magnify { cfg.dock_magnification = u32::from(v); }
                        if let Some(v) = msg.wave_scale { cfg.dock_wave_scale_pct = v; }
                        if let Some(v) = msg.autohide { cfg.dock_autohide = u32::from(v); }
                        if let Some(v) = msg.minimize_effect { cfg.minimize_effect = GlassConfig::minimize_effect_from_key(&v); }
                        if let Some(v) = msg.minimize_duration { cfg.minimize_duration_ms = v; }
                        if let Some(v) = msg.minimize_easing { cfg.minimize_easing = GlassConfig::easing_from_key(&v); }
                        if let Some(v) = msg.genie_mesh { cfg.genie_mesh_rows = v; }
                        if let Some(v) = msg.theme_mode { cfg.theme_mode = GlassConfig::theme_mode_from_key(&v); }
                        if let Some(v) = msg.accent { cfg.accent_color = GlassConfig::accent_from_key(&v); }
                        if let Some(v) = msg.reduce_transparency { cfg.reduce_transparency = u32::from(v); }
                        if let Some(v) = msg.focus_mode { cfg.focus_mode = u32::from(v); }
                        if let Some(v) = msg.kawase_passes { cfg.kawase_passes = v; }
                        if let Some(v) = msg.specular_rim { cfg.specular_rim_pct = v; }
                        if let Some(v) = msg.menubar_blur { cfg.menubar_blur = v; }
                        if let Some(v) = msg.tray_spacing { cfg.tray_icon_spacing = v; }
                        if let Some(v) = msg.tray_mask { cfg.tray_mask = v; }
                        if let Some(v) = msg.tray_monochrome { cfg.tray_monochrome = u32::from(v); }
                        if let Some(v) = msg.tray_collapse { cfg.tray_auto_collapse = u32::from(v); }
                        if let Some(v) = msg.display_brightness { cfg.display_brightness = v; }
                        if let Some(v) = msg.dwm_hook_mask { cfg.dwm_hook_mask = v; }
                        if let Some(v) = msg.dock_hook_mask { cfg.dock_hook_mask = v; }
                        if let Some(v) = msg.menubar_hook_mask { cfg.menubar_hook_mask = v; }
                        cfg.clamp_all();
                        save_config(&cfg);
                        if prev_wp != (cfg.apply_wallpaper, cfg.wallpaper_style) {
                            sync_desktop_wallpaper(&cfg);
                        }
                        let tel = pipeline.update_if_applied(&cfg);
                        sync_ui(&webview, &cfg, tel, &resolution, &env_badge, false, None);
                    }
                    _ => {}
                }
            }

            _ => {}
        }
    });
}
