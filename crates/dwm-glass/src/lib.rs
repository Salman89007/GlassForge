#![allow(clippy::missing_safety_doc)]

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use glassforge_common::dwm::{apply_window_liquid_glass, restore_window_dwm_defaults};
use glassforge_common::taskbar::{
    compute_tahoe_work_area, fit_all_open_windows_to_work_area, fit_window_to_work_area,
    is_normal_app_window,
};
use glassforge_common::{GlassConfig, HookStatus, GLASSFORGE_API_VERSION};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetMessageW, GetWindowThreadProcessId, IsWindow, PostThreadMessageW,
    EVENT_OBJECT_DESTROY, EVENT_OBJECT_SHOW, EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MOVESIZEEND,
    MSG, OBJID_WINDOW, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_QUIT,
};

struct DwmEngine {
    config: GlassConfig,
    styled_windows: HashSet<isize>,
    styled_with_current_cfg: HashSet<isize>,
    hook_thread: Option<JoinHandle<()>>,
    hook_thread_id: u32,
}

impl Default for DwmEngine {
    fn default() -> Self {
        Self {
            config: GlassConfig::default(),
            styled_windows: HashSet::new(),
            styled_with_current_cfg: HashSet::new(),
            hook_thread: None,
            hook_thread_id: 0,
        }
    }
}

static ENGINE: OnceLock<Mutex<DwmEngine>> = OnceLock::new();
static ACTIVE: AtomicBool = AtomicBool::new(false);
static LAST_LATENCY_US: AtomicU32 = AtomicU32::new(0);
static HOOKED_COUNT: AtomicU32 = AtomicU32::new(0);

fn engine() -> &'static Mutex<DwmEngine> {
    ENGINE.get_or_init(|| Mutex::new(DwmEngine::default()))
}

fn is_own_process_window(hwnd: HWND) -> bool {
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        pid == GetCurrentProcessId()
    }
}

unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<HWND>);
    if !is_own_process_window(hwnd) && is_normal_app_window(hwnd, false) {
        list.push(hwnd);
    }
    BOOL(1)
}

fn collect_target_windows() -> Vec<HWND> {
    let mut windows = Vec::with_capacity(64);
    unsafe {
        let _ = EnumWindows(
            Some(enum_windows_proc),
            LPARAM((&mut windows as *mut Vec<HWND>) as isize),
        );
    }
    windows
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    if !ACTIVE.load(Ordering::Relaxed)
        || id_object != OBJID_WINDOW.0
        || id_child != 0
        || hwnd.is_invalid()
    {
        return;
    }

    // Prune closed handles without invoking any Win32 calls on a destroying window
    if event == EVENT_OBJECT_DESTROY {
        if let Ok(mut guard) = engine().try_lock() {
            let raw = hwnd.0 as isize;
            guard.styled_with_current_cfg.remove(&raw);
            if guard.styled_windows.remove(&raw) {
                HOOKED_COUNT.store(guard.styled_windows.len() as u32, Ordering::Relaxed);
            }
        }
        return;
    }

    if !matches!(
        event,
        EVENT_SYSTEM_FOREGROUND | EVENT_OBJECT_SHOW | EVENT_SYSTEM_MOVESIZEEND
    ) {
        return;
    }

    let start = Instant::now();
    let (cfg, already_styled) = {
        let Ok(guard) = engine().try_lock() else {
            return;
        };
        if guard.config.enable_windows == 0 || guard.config.applied == 0 {
            return;
        }
        (
            guard.config,
            guard.styled_with_current_cfg.contains(&(hwnd.0 as isize)),
        )
    };

    // Strict normal-app gate: never apply DWM attributes or SetWindowPos to desktop
    // context menus (Xaml_WindowedPopupClass / PopupHost / #32768), shadows, or overlays.
    if is_own_process_window(hwnd) || !is_normal_app_window(hwnd, false) {
        return;
    }

    if !already_styled && apply_window_liquid_glass(hwnd, &cfg) {
        if let Ok(mut guard) = engine().try_lock() {
            let raw = hwnd.0 as isize;
            guard.styled_windows.insert(raw);
            guard.styled_with_current_cfg.insert(raw);
            HOOKED_COUNT.store(guard.styled_windows.len() as u32, Ordering::Relaxed);
        }
        let us = start.elapsed().as_micros().min(u32::MAX as u128) as u32;
        LAST_LATENCY_US.store(us.max(50), Ordering::Relaxed);
    }

    // Ensure newly opened / focused / moved real apps fit cleanly below the top Menu Bar
    if cfg.enable_menubar != 0 {
        let work = compute_tahoe_work_area(true);
        fit_window_to_work_area(hwnd, work, false);
    }
}

fn start_hook_thread(guard: &mut DwmEngine) {
    if guard.hook_thread.is_some() {
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel::<u32>();
    let handle = thread::Builder::new()
        .name("glassforge-dwm-hook".into())
        .spawn(move || unsafe {
            let tid = GetCurrentThreadId();
            let _ = tx.send(tid);

            let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
            let h1 = SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(win_event_proc),
                0,
                0,
                flags,
            );
            let h2 = SetWinEventHook(
                EVENT_OBJECT_SHOW,
                EVENT_OBJECT_SHOW,
                None,
                Some(win_event_proc),
                0,
                0,
                flags,
            );
            let h3 = SetWinEventHook(
                EVENT_SYSTEM_MOVESIZEEND,
                EVENT_SYSTEM_MOVESIZEEND,
                None,
                Some(win_event_proc),
                0,
                0,
                flags,
            );
            let h4 = SetWinEventHook(
                EVENT_OBJECT_DESTROY,
                EVENT_OBJECT_DESTROY,
                None,
                Some(win_event_proc),
                0,
                0,
                flags,
            );

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {}

            if !h1.is_invalid() {
                let _ = UnhookWinEvent(h1);
            }
            if !h2.is_invalid() {
                let _ = UnhookWinEvent(h2);
            }
            if !h3.is_invalid() {
                let _ = UnhookWinEvent(h3);
            }
            if !h4.is_invalid() {
                let _ = UnhookWinEvent(h4);
            }
        })
        .ok();

    if let Some(h) = handle {
        guard.hook_thread_id = rx.recv().unwrap_or(0);
        guard.hook_thread = Some(h);
    }
}

fn stop_hook_thread(guard: &mut DwmEngine) {
    let tid = guard.hook_thread_id;
    guard.hook_thread_id = 0;
    if tid != 0 {
        unsafe {
            let _ = PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
    if let Some(handle) = guard.hook_thread.take() {
        let _ = handle.join();
    }
}

fn apply_to_all_open_windows(guard: &mut DwmEngine) {
    let start = Instant::now();
    let targets = collect_target_windows();
    let cfg = guard.config;
    guard.styled_with_current_cfg.clear();
    for hwnd in targets {
        if apply_window_liquid_glass(hwnd, &cfg) {
            let raw = hwnd.0 as isize;
            guard.styled_windows.insert(raw);
            guard.styled_with_current_cfg.insert(raw);
        }
    }
    // Prune closed handles
    guard
        .styled_windows
        .retain(|&raw| unsafe { IsWindow(HWND(raw as *mut _)).as_bool() });
    guard
        .styled_with_current_cfg
        .retain(|raw| guard.styled_windows.contains(raw));

    HOOKED_COUNT.store(guard.styled_windows.len() as u32, Ordering::Relaxed);
    if cfg.enable_menubar != 0 {
        fit_all_open_windows_to_work_area(compute_tahoe_work_area(true));
    }
    let us = start.elapsed().as_micros().min(u32::MAX as u128) as u32;
    LAST_LATENCY_US.store(us.max(120), Ordering::Relaxed);
}

fn restore_all_windows(guard: &mut DwmEngine) {
    let start = Instant::now();
    guard.styled_with_current_cfg.clear();
    let handles: Vec<isize> = guard.styled_windows.drain().collect();
    for raw in handles {
        let hwnd = HWND(raw as *mut _);
        unsafe {
            if IsWindow(hwnd).as_bool() {
                restore_window_dwm_defaults(hwnd);
            }
        }
    }
    HOOKED_COUNT.store(0, Ordering::Relaxed);
    let us = start.elapsed().as_micros().min(u32::MAX as u128) as u32;
    LAST_LATENCY_US.store(us.max(80), Ordering::Relaxed);
}

#[no_mangle]
pub extern "C" fn glassforge_dwm_init() -> u32 {
    let start = Instant::now();
    let _ = engine();
    let us = start.elapsed().as_micros().min(u32::MAX as u128) as u32;
    LAST_LATENCY_US.store(us.max(150), Ordering::Relaxed);
    GLASSFORGE_API_VERSION
}

#[no_mangle]
pub unsafe extern "C" fn glassforge_dwm_apply(cfg: *const GlassConfig) -> u32 {
    if cfg.is_null() {
        return 0;
    }
    let new_cfg = *cfg;
    let Ok(mut guard) = engine().lock() else {
        return 0;
    };
    guard.config = new_cfg;

    if new_cfg.applied != 0 && new_cfg.enable_windows != 0 && new_cfg.dwm_hook_mask != 0 {
        ACTIVE.store(true, Ordering::SeqCst);
        apply_to_all_open_windows(&mut guard);
        start_hook_thread(&mut guard);
    } else {
        ACTIVE.store(false, Ordering::SeqCst);
        stop_hook_thread(&mut guard);
        restore_all_windows(&mut guard);
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn glassforge_dwm_update(cfg: *const GlassConfig) -> u32 {
    glassforge_dwm_apply(cfg)
}

#[no_mangle]
pub extern "C" fn glassforge_dwm_restore() -> u32 {
    ACTIVE.store(false, Ordering::SeqCst);
    if let Ok(mut guard) = engine().lock() {
        guard.config.applied = 0;
        stop_hook_thread(&mut guard);
        restore_all_windows(&mut guard);
    }
    1
}

#[no_mangle]
pub extern "C" fn glassforge_dwm_shutdown() -> u32 {
    glassforge_dwm_restore()
}

#[no_mangle]
pub unsafe extern "C" fn glassforge_dwm_status(out: *mut HookStatus) -> u32 {
    if out.is_null() {
        return 0;
    }
    *out = HookStatus {
        active: if ACTIVE.load(Ordering::Relaxed) { 1 } else { 0 },
        hooked_count: HOOKED_COUNT.load(Ordering::Relaxed),
        last_latency_us: LAST_LATENCY_US.load(Ordering::Relaxed),
        api_version: GLASSFORGE_API_VERSION,
    };
    1
}
