use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use glassforge_common::taskbar::{
    find_all_taskbar_windows, get_primary_monitor_info, get_work_area, set_work_area,
};
use windows::Win32::Foundation::RECT;
use windows::Win32::UI::WindowsAndMessaging::{
    IsWindowVisible, SetWindowPos, ShowWindow, HWND_TOPMOST, SWP_HIDEWINDOW, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW,
};

/// Completely hides the Windows 11 taskbar on primary and secondary monitors,
/// keeps Explorer from popping it back up via a lightweight watchdog, and cleanly
/// restores taskbar visibility and monitor work area on exit or restore.
pub struct TaskbarHider {
    running: Arc<AtomicBool>,
    watchdog: Option<JoinHandle<()>>,
    saved_work_area: Mutex<Option<RECT>>,
}

impl Default for TaskbarHider {
    fn default() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            watchdog: None,
            saved_work_area: Mutex::new(None),
        }
    }
}

impl TaskbarHider {
    pub fn hide_completely(&mut self, reserve_top_menubar: bool, reserve_bottom_dock: bool) {
        // Save the true Windows 11 work area once before we touch it
        if let Ok(mut saved) = self.saved_work_area.lock() {
            if saved.is_none() {
                let current = get_work_area();
                if current.right > current.left && current.bottom > current.top {
                    *saved = Some(current);
                }
            }
        }

        hide_all_taskbars_now();
        self.apply_tahoe_work_area(reserve_top_menubar, reserve_bottom_dock);

        if !self.running.swap(true, Ordering::SeqCst) {
            let flag = Arc::clone(&self.running);
            let handle = thread::Builder::new()
                .name("glassforge-taskbar-guard".into())
                .spawn(move || {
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
                        thread::sleep(Duration::from_millis(120));
                    }
                })
                .ok();
            self.watchdog = handle;
        }
    }

    pub fn apply_tahoe_work_area(&self, reserve_top_menubar: bool, reserve_bottom_dock: bool) {
        let mon = get_primary_monitor_info();
        let dpi = mon.dpi_scale.clamp(1.0, 2.5);
        let top_pad = if reserve_top_menubar {
            (30.0 * dpi).round() as i32
        } else {
            0
        };
        let bottom_pad = if reserve_bottom_dock {
            (80.0 * dpi).round() as i32
        } else {
            0
        };
        let target = RECT {
            left: mon.full_rect.left,
            top: mon.full_rect.top + top_pad,
            right: mon.full_rect.right,
            bottom: (mon.full_rect.bottom - bottom_pad).max(mon.full_rect.top + top_pad + 300),
        };
        set_work_area(target);
    }

    pub fn restore_completely(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(handle) = self.watchdog.take() {
            let _ = handle.join();
        }

        // Unhide primary & all secondary taskbars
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

        // Restore original work area cleanly
        if let Ok(mut saved) = self.saved_work_area.lock() {
            if let Some(orig) = saved.take() {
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
