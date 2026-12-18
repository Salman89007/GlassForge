use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use glassforge_common::taskbar::{
    find_all_taskbar_windows, get_primary_monitor_info, get_work_area, set_work_area,
};
use glassforge_common::{GlassConfig, DOCK_POS_LEFT, DOCK_POS_RIGHT};
use windows::Win32::Foundation::RECT;
use windows::Win32::UI::WindowsAndMessaging::{
    IsWindowVisible, SetWindowPos, ShowWindow, HWND_TOPMOST, SWP_HIDEWINDOW, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW,
};

/// Completely hides the Windows 11 taskbar on primary and secondary monitors,
/// keeps Explorer from popping it back up via a lightweight watchdog, adjusts the
/// monitor work area for the active Tahoe Dock edge/auto-hide state, and cleanly
/// restores taskbar visibility and work area on exit or restore.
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
    pub fn hide_completely(&mut self, cfg: &GlassConfig) {
        if let Ok(mut saved) = self.saved_work_area.lock() {
            if saved.is_none() {
                let current = get_work_area();
                if current.right > current.left && current.bottom > current.top {
                    *saved = Some(current);
                }
            }
        }

        hide_all_taskbars_now();
        self.apply_tahoe_work_area(cfg);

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

    pub fn apply_tahoe_work_area(&self, cfg: &GlassConfig) {
        if (cfg.dock_hook_mask & 0b0001) == 0 {
            return;
        }
        let mon = get_primary_monitor_info();
        let dpi = mon.dpi_scale.clamp(1.0, 2.5);
        let top_pad = if cfg.enable_menubar != 0 {
            (30.0 * dpi).round() as i32
        } else {
            0
        };

        let dock_pad = if cfg.dock_autohide != 0 {
            0
        } else {
            let base = (cfg.dock_icon_size.clamp(32, 52) as f32) + 38.0;
            (base * dpi).round() as i32
        };

        let (left_pad, right_pad, bottom_pad) = match cfg.dock_position {
            DOCK_POS_LEFT => (dock_pad, 0, 0),
            DOCK_POS_RIGHT => (0, dock_pad, 0),
            _ => (0, 0, dock_pad),
        };

        let target = RECT {
            left: mon.full_rect.left + left_pad,
            top: mon.full_rect.top + top_pad,
            right: (mon.full_rect.right - right_pad).max(mon.full_rect.left + left_pad + 400),
            bottom: (mon.full_rect.bottom - bottom_pad).max(mon.full_rect.top + top_pad + 300),
        };
        set_work_area(target);
    }

    pub fn restore_completely(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        if let Some(handle) = self.watchdog.take() {
            let _ = handle.join();
        }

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
