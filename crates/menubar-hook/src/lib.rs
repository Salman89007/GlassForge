#![allow(clippy::missing_safety_doc)]

mod about_mac;
mod control_center;
mod glass_menu;
mod menubar_window;
mod notification_center;
mod spotlight;
mod system_info;

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use glassforge_common::{GlassConfig, HookStatus, HostActionCallback, GLASSFORGE_API_VERSION};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{IsWindow, PostMessageW};

use crate::menubar_window::{
    run_menubar_loop, WM_MENUBAR_ABOUT_MAC, WM_MENUBAR_NOTIFICATIONS, WM_MENUBAR_SPOTLIGHT,
    WM_MENUBAR_STOP, WM_MENUBAR_UPDATE,
};

struct MenuBarEngine {
    config: GlassConfig,
    hwnd: isize,
    thread: Option<JoinHandle<()>>,
    callback: Option<HostActionCallback>,
}

impl Default for MenuBarEngine {
    fn default() -> Self {
        Self {
            config: GlassConfig::default(),
            hwnd: 0,
            thread: None,
            callback: None,
        }
    }
}

static ENGINE: OnceLock<Mutex<MenuBarEngine>> = OnceLock::new();
static ACTIVE: AtomicBool = AtomicBool::new(false);
static LAST_LATENCY_US: AtomicU32 = AtomicU32::new(0);

fn engine() -> &'static Mutex<MenuBarEngine> {
    ENGINE.get_or_init(|| Mutex::new(MenuBarEngine::default()))
}

pub(crate) fn dispatch_host_action(action: u32, param: u32) {
    let cb = engine().lock().ok().and_then(|g| g.callback);
    if let Some(func) = cb {
        func(action, param);
    }
}

fn post_menubar_msg(msg: u32) -> u32 {
    if let Ok(guard) = engine().lock() {
        if guard.hwnd != 0 {
            let hwnd = HWND(guard.hwnd as *mut _);
            unsafe {
                if IsWindow(hwnd).as_bool() {
                    let _ = PostMessageW(hwnd, msg, WPARAM(0), LPARAM(0));
                    return 1;
                }
            }
        }
    }
    0
}

fn ensure_started(guard: &mut MenuBarEngine) {
    if guard.hwnd != 0 && unsafe { IsWindow(HWND(guard.hwnd as *mut _)).as_bool() } {
        let boxed = Box::into_raw(Box::new(guard.config));
        unsafe {
            let _ = PostMessageW(
                HWND(guard.hwnd as *mut _),
                WM_MENUBAR_UPDATE,
                WPARAM(0),
                LPARAM(boxed as isize),
            );
        }
        return;
    }

    let cfg = guard.config;
    let (tx, rx) = std::sync::mpsc::channel::<isize>();
    let handle = thread::Builder::new()
        .name("glassforge-menubar".into())
        .spawn(move || run_menubar_loop(cfg, tx))
        .ok();

    if let Some(h) = handle {
        guard.hwnd = rx.recv().unwrap_or(0);
        guard.thread = Some(h);
    }
}

fn stop_menubar(guard: &mut MenuBarEngine) {
    let raw = guard.hwnd;
    guard.hwnd = 0;
    if raw != 0 {
        unsafe {
            let hwnd = HWND(raw as *mut _);
            if IsWindow(hwnd).as_bool() {
                let _ = PostMessageW(hwnd, WM_MENUBAR_STOP, WPARAM(0), LPARAM(0));
            }
        }
    }
    if let Some(handle) = guard.thread.take() {
        let _ = handle.join();
    }
}

#[no_mangle]
pub extern "C" fn glassforge_menubar_init() -> u32 {
    let start = Instant::now();
    let _ = engine();
    let us = start.elapsed().as_micros().min(u32::MAX as u128) as u32;
    LAST_LATENCY_US.store(us.max(90), Ordering::Relaxed);
    GLASSFORGE_API_VERSION
}

#[no_mangle]
pub extern "C" fn glassforge_menubar_set_callback(cb: HostActionCallback) -> u32 {
    if let Ok(mut guard) = engine().lock() {
        guard.callback = Some(cb);
        1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn glassforge_menubar_apply(cfg: *const GlassConfig) -> u32 {
    if cfg.is_null() {
        return 0;
    }
    let start = Instant::now();
    let new_cfg = *cfg;
    let Ok(mut guard) = engine().lock() else {
        return 0;
    };
    guard.config = new_cfg;

    if new_cfg.applied != 0 && new_cfg.enable_menubar != 0 {
        ensure_started(&mut guard);
        ACTIVE.store(guard.hwnd != 0, Ordering::SeqCst);
    } else {
        ACTIVE.store(false, Ordering::SeqCst);
        stop_menubar(&mut guard);
    }

    let us = start.elapsed().as_micros().min(u32::MAX as u128) as u32;
    LAST_LATENCY_US.store(us.max(100), Ordering::Relaxed);
    1
}

#[no_mangle]
pub unsafe extern "C" fn glassforge_menubar_update(cfg: *const GlassConfig) -> u32 {
    glassforge_menubar_apply(cfg)
}

#[no_mangle]
pub extern "C" fn glassforge_menubar_toggle_spotlight() -> u32 {
    post_menubar_msg(WM_MENUBAR_SPOTLIGHT)
}

#[no_mangle]
pub extern "C" fn glassforge_menubar_open_about_mac() -> u32 {
    post_menubar_msg(WM_MENUBAR_ABOUT_MAC)
}

#[no_mangle]
pub extern "C" fn glassforge_menubar_toggle_notifications() -> u32 {
    post_menubar_msg(WM_MENUBAR_NOTIFICATIONS)
}

#[no_mangle]
pub extern "C" fn glassforge_menubar_restore() -> u32 {
    ACTIVE.store(false, Ordering::SeqCst);
    if let Ok(mut guard) = engine().lock() {
        guard.config.applied = 0;
        stop_menubar(&mut guard);
    }
    1
}

#[no_mangle]
pub extern "C" fn glassforge_menubar_shutdown() -> u32 {
    glassforge_menubar_restore()
}

#[no_mangle]
pub unsafe extern "C" fn glassforge_menubar_status(out: *mut HookStatus) -> u32 {
    if out.is_null() {
        return 0;
    }
    let active = ACTIVE.load(Ordering::Relaxed);
    *out = HookStatus {
        active: if active { 1 } else { 0 },
        hooked_count: if active { 1 } else { 0 },
        last_latency_us: LAST_LATENCY_US.load(Ordering::Relaxed),
        api_version: GLASSFORGE_API_VERSION,
    };
    1
}
