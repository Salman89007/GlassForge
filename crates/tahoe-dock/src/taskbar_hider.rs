use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use glassforge_common::taskbar::{
    compute_tahoe_work_area, find_all_taskbar_windows, fit_all_open_windows_to_work_area,
    get_taskbar_appbar_state, get_work_area, is_popup_menu_active, save_shell_backup_if_missing,
    set_taskbar_appbar_state, set_taskbar_autohide_state, set_work_area, take_shell_backup,
};
use glassforge_common::GlassConfig;
use windows::Win32::Foundation::RECT;
use windows::Win32::UI::WindowsAndMessaging::{
    IsWindowVisible, SetWindowPos, ShowWindow, HWND_TOPMOST, SWP_HIDEWINDOW, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW,
};

/// Completely hides the Windows 11 taskbar on primary and secondary monitors,
/// switches Explorer's taskbar AppBar state to `ABS_AUTOHIDE` so Explorer releases its
/// 48px bottom reservation (eliminating the empty bottom strip), enforces the exact
/// Tahoe work area `(0, bar_h, screen_w, screen_h)` so every app fits cleanly below the
/// Menu Bar and utilizes 100% of the vertical space, and cleanly restores taskbar
/// visibility, AppBar state, and work area on exit or restore.
pub struct TaskbarHider {
    running: Arc<AtomicBool>,
    menubar_enabled: Arc<AtomicBool>,
    enforce_work_area: Arc<AtomicBool>,
    watchdog: Option<JoinHandle<()>>,
    saved_work_area: Mutex<Option<RECT>>,
    saved_taskbar_state: Mutex<Option<usize>>,
}

impl Default for TaskbarHider {
    fn default() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            menubar_enabled: Arc::new(AtomicBool::new(true)),
            enforce_work_area: Arc::new(AtomicBool::new(true)),
            watchdog: None,
            saved_work_area: Mutex::new(None),
            saved_taskbar_state: Mutex::new(None),
        }
    }
}

impl TaskbarHider {
    pub fn hide_completely(&mut self, cfg: &GlassConfig) {
        let orig_work = get_work_area();
        let orig_state = get_taskbar_appbar_state();

        if let Ok(mut saved_rc) = self.saved_work_area.lock() {
            if saved_rc.is_none() && orig_work.right > orig_work.left && orig_work.bottom > orig_work.top
            {
                *saved_rc = Some(orig_work);
            }
        }
        if let Ok(mut saved_st) = self.saved_taskbar_state.lock() {
            if saved_st.is_none() {
                *saved_st = Some(orig_state);
            }
        }

        save_shell_backup_if_missing(orig_state, orig_work);

        // Release Explorer's 48px bottom taskbar reservation cleanly so zero empty strip remains
        set_taskbar_autohide_state(true);
        hide_all_taskbars_now();

        self.menubar_enabled
            .store(cfg.enable_menubar != 0, Ordering::SeqCst);
        self.enforce_work_area
            .store((cfg.dock_hook_mask & 0b0001) != 0, Ordering::SeqCst);

        self.apply_tahoe_work_area(cfg);

        if !self.running.swap(true, Ordering::SeqCst) {
            let flag = Arc::clone(&self.running);
            let mb_flag = Arc::clone(&self.menubar_enabled);
            let wa_flag = Arc::clone(&self.enforce_work_area);
            let handle = thread::Builder::new()
                .name("glassforge-taskbar-guard".into())
                .spawn(move || {
                    let mut ticks = 0u32;
                    while flag.load(Ordering::Relaxed) {
                        for hwnd in find_all_taskbar_windows() {
                            unsafe {
                                if IsWindowVisible(hwnd).as_bool() {
                                    let _ = ShowWindow(hwnd, SW_HIDE);
                                    let _ = SetWindowPos(
                                        hwnd,
                                        None,
                                        0,
                                        0,
                                        0,
                                        0,
                                        SWP_HIDEWINDOW
                                            | SWP_NOMOVE
                                            | SWP_NOSIZE
                                            | SWP_NOZORDER
                                            | SWP_NOACTIVATE,
                                    );
                                }
                            }
                        }

                        // Periodically verify Explorer hasn't re-created a 48px empty bottom strip
                        // or cleared the top Menu Bar reservation. Never broadcast SPI_SETWORKAREA
                        // while a desktop or app right-click context menu is active.
                        ticks = ticks.wrapping_add(1);
                        if ticks % 5 == 0
                            && wa_flag.load(Ordering::Relaxed)
                            && !is_popup_menu_active()
                        {
                            let expected = compute_tahoe_work_area(mb_flag.load(Ordering::Relaxed));
                            let cur = get_work_area();
                            let drifted = (cur.top - expected.top).abs() > 2
                                || (cur.bottom - expected.bottom).abs() > 2
                                || (cur.left - expected.left).abs() > 2
                                || (cur.right - expected.right).abs() > 2;
                            if drifted {
                                set_work_area(expected);
                            }
                        }

                        thread::sleep(Duration::from_millis(140));
                    }
                })
                .ok();
            self.watchdog = handle;
        }
    }

    pub fn apply_tahoe_work_area(&self, cfg: &GlassConfig) {
        self.menubar_enabled
            .store(cfg.enable_menubar != 0, Ordering::SeqCst);
        let enforce = (cfg.dock_hook_mask & 0b0001) != 0;
        self.enforce_work_area.store(enforce, Ordering::SeqCst);
        if !enforce {
            return;
        }
        // Full vertical utilization from right below the top Menu Bar all the way to the
        // bottom screen edge — ZERO empty strip around the floating Tahoe Dock.
        let target = compute_tahoe_work_area(cfg.enable_menubar != 0);
        set_work_area(target);
        fit_all_open_windows_to_work_area(target);
    }

    pub fn restore_completely(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(handle) = self.watchdog.take() {
            let _ = handle.join();
        }

        let backup = take_shell_backup();

        // Restore original taskbar auto-hide state before re-showing Shell_TrayWnd
        let orig_state = self
            .saved_taskbar_state
            .lock()
            .ok()
            .and_then(|mut g| g.take())
            .or_else(|| backup.map(|(st, _)| st))
            .unwrap_or(0);
        set_taskbar_appbar_state(orig_state);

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
            }
        }

        let orig_work = self
            .saved_work_area
            .lock()
            .ok()
            .and_then(|mut g| g.take())
            .or_else(|| backup.map(|(_, rc)| rc));
        if let Some(orig) = orig_work {
            if orig.right > orig.left && orig.bottom > orig.top {
                set_work_area(orig);
            }
        }
    }

    pub fn is_hidden(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
}

fn hide_all_taskbars_now() {
    for hwnd in find_all_taskbar_windows() {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_HIDEWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}
