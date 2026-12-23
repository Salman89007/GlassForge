#![allow(clippy::missing_safety_doc)]

mod app_switcher;
mod apps;
mod dock_menu;
mod dock_window;
mod folder_stack;
mod genie_anim;
mod launchpad;
mod mission_control;
mod stage_manager;
mod taskbar_hider;

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use glassforge_common::{GlassConfig, HookStatus, HostActionCallback, GLASSFORGE_API_VERSION};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{IsWindow, PostMessageW};

use crate::dock_window::{
    run_dock_loop, WM_DOCK_APP_SWITCHER, WM_DOCK_LAUNCHPAD, WM_DOCK_MISSION_CONTROL, WM_DOCK_STOP,
    WM_DOCK_UPDATE,
};
use crate::taskbar_hider::TaskbarHider;

struct DockEngine {
    config: GlassConfig,
    hwnd: isize,
    thread: Option<JoinHandle<()>>,
    hider: TaskbarHider,
    callback: Option<HostActionCallback>,
}

impl Default for DockEngine {
    fn default() -> Self {
        Self {
            config: GlassConfig::default(),
            hwnd: 0,
            thread: None,
            hider: TaskbarHider::default(),
            callback: None,
        }
    }
}

static ENGINE: OnceLock<Mutex<DockEngine>> = OnceLock::new();
static ACTIVE: AtomicBool = AtomicBool::new(false);
static LAST_LATENCY_US: AtomicU32 = AtomicU32::new(0);

fn engine() -> &'static Mutex<DockEngine> {
    ENGINE.get_or_init(|| Mutex::new(DockEngine::default()))
}

pub(crate) fn dispatch_host_action(action: u32, param: u32) {
    let cb = engine().lock().ok().and_then(|g| g.callback);
    if let Some(func) = cb {
        func(action, param);
    }
}

fn post_dock_msg(msg: u32) -> u32 {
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

fn ensure_dock_started(guard: &mut DockEngine) {
    if guard.hwnd != 0 && unsafe { IsWindow(HWND(guard.hwnd as *mut _)).as_bool() } {
        let boxed = Box::into_raw(Box::new(guard.config));
        unsafe {
            let _ = PostMessageW(
                HWND(guard.hwnd as *mut _),
                WM_DOCK_UPDATE,
                WPARAM(0),
                LPARAM(boxed as isize),
            );
        }
        return;
    }

    let cfg = guard.config;
    let (tx, rx) = std::sync::mpsc::channel::<isize>();
    let handle = thread::Builder::new()
        .name("glassforge-tahoe-dock".into())
        .spawn(move || run_dock_loop(cfg, tx))
        .ok();

    if let Some(h) = handle {
        guard.hwnd = rx.recv().unwrap_or(0);
        guard.thread = Some(h);
    }
}

fn stop_dock_window(guard: &mut DockEngine) {
    let raw = guard.hwnd;
    guard.hwnd = 0;
    if raw != 0 {
        unsafe {
            let hwnd = HWND(raw as *mut _);
            if IsWindow(hwnd).as_bool() {
                let _ = PostMessageW(hwnd, WM_DOCK_STOP, WPARAM(0), LPARAM(0));
            }
        }
    }
    if let Some(handle) = guard.thread.take() {
        let _ = handle.join();
    }
}

#[no_mangle]
pub extern "C" fn glassforge_dock_init() -> u32 {
    let start = Instant::now();
    let _ = engine();
    let us = start.elapsed().as_micros().min(u32::MAX as u128) as u32;
    LAST_LATENCY_US.store(us.max(120), Ordering::Relaxed);
    GLASSFORGE_API_VERSION
}

#[no_mangle]
pub extern "C" fn glassforge_dock_set_callback(cb: HostActionCallback) -> u32 {
    if let Ok(mut guard) = engine().lock() {
        guard.callback = Some(cb);
        1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn glassforge_dock_apply(cfg: *const GlassConfig) -> u32 {
    if cfg.is_null() {
        return 0;
    }
    let start = Instant::now();
    let new_cfg = *cfg;
    let Ok(mut guard) = engine().lock() else {
        return 0;
    };
    guard.config = new_cfg;

    if new_cfg.applied != 0 && new_cfg.enable_dock != 0 && new_cfg.dock_hook_mask != 0 {
        guard.hider.hide_completely(&new_cfg);
        ensure_dock_started(&mut guard);
        ACTIVE.store(guard.hwnd != 0, Ordering::SeqCst);
    } else {
        ACTIVE.store(false, Ordering::SeqCst);
        stop_dock_window(&mut guard);
        guard.hider.restore_completely();
    }

    let us = start.elapsed().as_micros().min(u32::MAX as u128) as u32;
    LAST_LATENCY_US.store(us.max(180), Ordering::Relaxed);
    1
}

#[no_mangle]
pub unsafe extern "C" fn glassforge_dock_update(cfg: *const GlassConfig) -> u32 {
    glassforge_dock_apply(cfg)
}

#[no_mangle]
pub extern "C" fn glassforge_dock_toggle_launchpad() -> u32 {
    post_dock_msg(WM_DOCK_LAUNCHPAD)
}

#[no_mangle]
pub extern "C" fn glassforge_dock_toggle_mission_control() -> u32 {
    post_dock_msg(WM_DOCK_MISSION_CONTROL)
}

#[no_mangle]
pub extern "C" fn glassforge_dock_toggle_app_switcher() -> u32 {
    post_dock_msg(WM_DOCK_APP_SWITCHER)
}

#[no_mangle]
pub extern "C" fn glassforge_dock_restore() -> u32 {
    ACTIVE.store(false, Ordering::SeqCst);
    if let Ok(mut guard) = engine().lock() {
        guard.config.applied = 0;
        stop_dock_window(&mut guard);
        guard.hider.restore_completely();
    }
    1
}

#[no_mangle]
pub extern "C" fn glassforge_dock_shutdown() -> u32 {
    glassforge_dock_restore()
}

#[no_mangle]
pub unsafe extern "C" fn glassforge_dock_status(out: *mut HookStatus) -> u32 {
    if out.is_null() {
        return 0;
    }
    let active = ACTIVE.load(Ordering::Relaxed);
    let hidden = engine()
        .lock()
        .map(|g| g.hider.is_hidden())
        .unwrap_or(false);
    *out = HookStatus {
        active: if active { 1 } else { 0 },
        hooked_count: if hidden { 1 } else { 0 },
        last_latency_us: LAST_LATENCY_US.load(Ordering::Relaxed),
        api_version: GLASSFORGE_API_VERSION,
    };
    1
}
