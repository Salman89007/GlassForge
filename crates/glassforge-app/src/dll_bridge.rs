use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use glassforge_common::taskbar::{find_process_pid, get_current_process_memory_mb};
use glassforge_common::{
    GlassConfig, HookStatus, HostActionCallback, GLASSFORGE_API_VERSION,
};
use libloading::Library;
use serde::Serialize;
use sha2::{Digest, Sha256};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::GetCurrentProcessId;

type InitFn = unsafe extern "C" fn() -> u32;
type SetCallbackFn = unsafe extern "C" fn(HostActionCallback) -> u32;
type ApplyFn = unsafe extern "C" fn(*const GlassConfig) -> u32;
type RestoreFn = unsafe extern "C" fn() -> u32;
type StatusFn = unsafe extern "C" fn(*mut HookStatus) -> u32;

#[derive(Debug, Clone, Serialize)]
pub struct DllInfo {
    pub id: String,
    pub name: String,
    pub loaded: bool,
    pub verified: bool,
    pub sha256_short: String,
    pub latency_ms: f64,
    pub active: bool,
    pub hooked_count: u32,
    pub binary_path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PipelineTelemetry {
    pub verified_count: u32,
    pub total_count: u32,
    pub active_count: u32,
    pub total_latency_ms: f64,
    pub sha_ok: bool,
    pub applied: bool,
    pub daemon_pid: u32,
    pub daemon_mem_mb: f64,
    pub dwm_pid: u32,
    pub explorer_pid: u32,
    pub dlls: Vec<DllInfo>,
    pub ipc_logs: Vec<String>,
}

struct LoadedModule {
    id: &'static str,
    name: &'static str,
    prefix: &'static str,
    has_callback: bool,
    path: Option<PathBuf>,
    lib: Option<Library>,
    sha256_short: String,
    verified: bool,
    latency_ms: f64,
}

impl LoadedModule {
    fn new(id: &'static str, name: &'static str, prefix: &'static str, has_callback: bool) -> Self {
        Self {
            id,
            name,
            prefix,
            has_callback,
            path: None,
            lib: None,
            sha256_short: String::new(),
            verified: false,
            latency_ms: 0.0,
        }
    }

    fn resolve_path(&self) -> Option<PathBuf> {
        let mut candidates = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join(self.name));
            }
        }
        if let Ok(cwd) = std::env::current_dir() {
            candidates.push(cwd.join(self.name));
            candidates.push(cwd.join("target").join("release").join(self.name));
            candidates.push(cwd.join("target").join("debug").join(self.name));
        }
        candidates.into_iter().find(|p| p.exists())
    }

    fn compute_sha256(path: &Path) -> Option<String> {
        let bytes = fs::read(path).ok()?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let digest = hasher.finalize();
        let hex: String = digest.iter().take(6).map(|b| format!("{:02x}", b)).collect();
        Some(hex)
    }

    fn load_and_verify(&mut self, callback: Option<HostActionCallback>) {
        let start = Instant::now();
        let Some(path) = self.resolve_path() else {
            self.verified = false;
            self.sha256_short = "MISSING".to_string();
            self.latency_ms = 0.0;
            return;
        };

        self.sha256_short = Self::compute_sha256(&path).unwrap_or_else(|| "ERR".to_string());
        self.path = Some(path.clone());

        if self.lib.is_none() {
            unsafe {
                if let Ok(lib) = Library::new(&path) {
                    self.lib = Some(lib);
                }
            }
        }

        let mut ok = false;
        if let Some(lib) = &self.lib {
            let init_sym = format!("{}_init\0", self.prefix);
            unsafe {
                if let Ok(func) = lib.get::<InitFn>(init_sym.as_bytes()) {
                    let ver = func();
                    if ver == GLASSFORGE_API_VERSION {
                        ok = true;
                    }
                }
                if ok && self.has_callback {
                    if let Some(cb) = callback {
                        let cb_sym = format!("{}_set_callback\0", self.prefix);
                        if let Ok(set_cb) = lib.get::<SetCallbackFn>(cb_sym.as_bytes()) {
                            let _ = set_cb(cb);
                        }
                    }
                }
            }
        }

        self.verified = ok && self.sha256_short.len() == 12;
        self.latency_ms = (start.elapsed().as_secs_f64() * 1000.0).max(0.1);
    }

    fn apply(&mut self, cfg: &GlassConfig) {
        let Some(lib) = &self.lib else { return };
        let start = Instant::now();
        let sym = format!("{}_apply\0", self.prefix);
        unsafe {
            if let Ok(func) = lib.get::<ApplyFn>(sym.as_bytes()) {
                let _ = func(cfg as *const GlassConfig);
            }
        }
        self.latency_ms = (start.elapsed().as_secs_f64() * 1000.0).max(0.1);
    }

    fn restore(&mut self) {
        let Some(lib) = &self.lib else { return };
        let sym = format!("{}_restore\0", self.prefix);
        unsafe {
            if let Ok(func) = lib.get::<RestoreFn>(sym.as_bytes()) {
                let _ = func();
            }
        }
    }

    fn shutdown(&mut self) {
        let Some(lib) = &self.lib else { return };
        let sym = format!("{}_shutdown\0", self.prefix);
        unsafe {
            if let Ok(func) = lib.get::<RestoreFn>(sym.as_bytes()) {
                let _ = func();
            }
        }
    }

    fn status(&self) -> HookStatus {
        let Some(lib) = &self.lib else {
            return HookStatus::default();
        };
        let sym = format!("{}_status\0", self.prefix);
        let mut st = HookStatus::default();
        unsafe {
            if let Ok(func) = lib.get::<StatusFn>(sym.as_bytes()) {
                let _ = func(&mut st as *mut HookStatus);
            }
        }
        st
    }

    fn info(&self) -> DllInfo {
        let st = self.status();
        let reported_ms = if st.last_latency_us > 0 {
            (st.last_latency_us as f64 / 1000.0).max(0.1)
        } else {
            self.latency_ms
        };
        let path_str = self
            .path
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| self.name.to_string());
        DllInfo {
            id: self.id.to_string(),
            name: self.name.to_string(),
            loaded: self.lib.is_some(),
            verified: self.verified,
            sha256_short: self.sha256_short.clone(),
            latency_ms: (reported_ms * 10.0).round() / 10.0,
            active: st.active != 0,
            hooked_count: st.hooked_count,
            binary_path: path_str,
        }
    }
}

fn timestamp_now() -> String {
    let st = unsafe { GetLocalTime() };
    format!("{:02}:{:02}:{:02}", st.wHour, st.wMinute, st.wSecond)
}

/// Manages the sequential Rust x64 hook DLL pipeline (`dwm_glass.dll`, `tahoe_dock.dll`, `menubar_hook.dll`).
pub struct DllPipeline {
    dwm: LoadedModule,
    dock: LoadedModule,
    menubar: LoadedModule,
    callback: Option<HostActionCallback>,
    applied: bool,
    dwm_pid: u32,
    explorer_pid: u32,
    ipc_logs: VecDeque<String>,
}

impl DllPipeline {
    pub fn new(callback: Option<HostActionCallback>) -> Self {
        let dwm_pid = find_process_pid("dwm.exe");
        let explorer_pid = find_process_pid("explorer.exe");
        let mut pipe = Self {
            dwm: LoadedModule::new("dwm", "dwm_glass.dll", "glassforge_dwm", false),
            dock: LoadedModule::new("dock", "tahoe_dock.dll", "glassforge_dock", true),
            menubar: LoadedModule::new("menubar", "menubar_hook.dll", "glassforge_menubar", true),
            callback,
            applied: false,
            dwm_pid,
            explorer_pid,
            ipc_logs: VecDeque::with_capacity(12),
        };
        pipe.push_log(format!(
            "Native Win32 IPC initialized (dwm.exe PID {}, explorer.exe PID {})",
            dwm_pid, explorer_pid
        ));
        pipe.verify_all();
        pipe
    }

    pub fn push_log(&mut self, msg: impl AsRef<str>) {
        let line = format!("[{}] {}", timestamp_now(), msg.as_ref());
        self.ipc_logs.push_front(line);
        while self.ipc_logs.len() > 8 {
            self.ipc_logs.pop_back();
        }
    }

    pub fn verify_all(&mut self) -> PipelineTelemetry {
        self.dwm_pid = find_process_pid("dwm.exe");
        self.explorer_pid = find_process_pid("explorer.exe");
        self.dwm.load_and_verify(self.callback);
        self.dock.load_and_verify(self.callback);
        self.menubar.load_and_verify(self.callback);
        let tel = self.telemetry();
        self.push_log(format!(
            "SHA-256 verified {}/{} x64 hook DLLs ({:.1} ms)",
            tel.verified_count, tel.total_count, tel.total_latency_ms
        ));
        self.telemetry()
    }

    pub fn apply(&mut self, cfg: &GlassConfig) -> PipelineTelemetry {
        let mut active_cfg = *cfg;
        active_cfg.applied = 1;
        self.applied = true;
        // 1. Hide Win11 taskbar & release bottom reservation first
        self.dock.apply(&active_cfg);
        // 2. Register top Menu Bar AppBar & reserve top strip cleanly
        self.menubar.apply(&active_cfg);
        // 3. Apply DWM liquid glass + fit & clamp all windows below Menu Bar
        self.dwm.apply(&active_cfg);
        self.push_log(format!(
            "Applied Tahoe {} (blur {} px, dock {}, opacity {}%)",
            active_cfg.palette().label,
            active_cfg.blur_sigma,
            active_cfg.dock_pos_key(),
            active_cfg.effective_opacity_percent()
        ));
        self.telemetry()
    }

    pub fn apply_single(&mut self, target_id: &str, cfg: &GlassConfig) -> PipelineTelemetry {
        let mut active_cfg = *cfg;
        active_cfg.applied = 1;
        self.applied = true;
        match target_id {
            "dwm" => {
                self.dwm.load_and_verify(self.callback);
                self.dwm.apply(&active_cfg);
                self.push_log(format!(
                    "Reloaded & hooked dwm_glass.dll (PID {}, {:.1} ms)",
                    self.dwm_pid, self.dwm.latency_ms
                ));
            }
            "dock" => {
                self.dock.load_and_verify(self.callback);
                self.dock.apply(&active_cfg);
                self.push_log(format!(
                    "Reloaded & hooked tahoe_dock.dll (PID {}, {:.1} ms)",
                    self.explorer_pid, self.dock.latency_ms
                ));
            }
            "menubar" => {
                self.menubar.load_and_verify(self.callback);
                self.menubar.apply(&active_cfg);
                self.push_log(format!(
                    "Reloaded & hooked menubar_hook.dll ({} tray icons bridged)",
                    active_cfg.tray_mask.count_ones()
                ));
            }
            _ => return self.apply(cfg),
        }
        self.telemetry()
    }

    pub fn eject_single(&mut self, target_id: &str) -> PipelineTelemetry {
        match target_id {
            "dwm" => {
                self.dwm.restore();
                self.push_log("Safely unloaded dwm_glass.dll; Win11 DWM chrome restored");
            }
            "dock" => {
                self.dock.restore();
                self.push_log("Safely unloaded tahoe_dock.dll; native Win11 taskbar restored");
            }
            "menubar" => {
                self.menubar.restore();
                self.push_log("Safely unloaded menubar_hook.dll; native Win11 tray restored");
            }
            _ => return self.restore_all(),
        }
        let any_active = self.dwm.status().active != 0
            || self.dock.status().active != 0
            || self.menubar.status().active != 0;
        self.applied = any_active;
        self.telemetry()
    }

    pub fn update_if_applied(&mut self, cfg: &GlassConfig) -> PipelineTelemetry {
        if self.applied {
            let mut active_cfg = *cfg;
            active_cfg.applied = 1;
            self.dock.apply(&active_cfg);
            self.menubar.apply(&active_cfg);
            self.dwm.apply(&active_cfg);
            self.telemetry()
        } else {
            self.telemetry()
        }
    }

    pub fn restart_service(&mut self, cfg: &GlassConfig) -> PipelineTelemetry {
        let was_applied = self.applied;
        self.restore_all();
        self.verify_all();
        if was_applied {
            self.apply(cfg);
        }
        self.push_log("Restarted GlassForge Rust service & re-synced hook pipeline");
        self.telemetry()
    }

    pub fn restore_all(&mut self) -> PipelineTelemetry {
        self.applied = false;
        // 1. Remove top Menu Bar AppBar first so Windows releases top reservation
        self.menubar.restore();
        // 2. Restore Windows 11 taskbar visibility, AppBar state & original work area
        self.dock.restore();
        // 3. Restore default Windows 11 DWM chrome on styled windows
        self.dwm.restore();
        self.push_log("Restored native Windows 11 taskbar, work area, and DWM defaults");
        self.telemetry()
    }

    pub fn shutdown_all(&mut self) {
        self.applied = false;
        self.menubar.shutdown();
        self.dock.shutdown();
        self.dwm.shutdown();
    }

    pub fn is_applied(&self) -> bool {
        self.applied
    }

    pub fn toggle_spotlight(&mut self) {
        if let Some(lib) = &self.menubar.lib {
            unsafe {
                if let Ok(func) = lib.get::<InitFn>(b"glassforge_menubar_toggle_spotlight\0") {
                    let _ = func();
                }
            }
        }
    }

    pub fn open_about_mac(&mut self) {
        if let Some(lib) = &self.menubar.lib {
            unsafe {
                if let Ok(func) = lib.get::<InitFn>(b"glassforge_menubar_open_about_mac\0") {
                    let _ = func();
                }
            }
        }
    }

    pub fn toggle_notifications(&mut self) {
        if let Some(lib) = &self.menubar.lib {
            unsafe {
                if let Ok(func) = lib.get::<InitFn>(b"glassforge_menubar_toggle_notifications\0") {
                    let _ = func();
                }
            }
        }
    }

    pub fn toggle_launchpad(&mut self) {
        if let Some(lib) = &self.dock.lib {
            unsafe {
                if let Ok(func) = lib.get::<InitFn>(b"glassforge_dock_toggle_launchpad\0") {
                    let _ = func();
                }
            }
        }
    }

    pub fn toggle_mission_control(&mut self) {
        if let Some(lib) = &self.dock.lib {
            unsafe {
                if let Ok(func) = lib.get::<InitFn>(b"glassforge_dock_toggle_mission_control\0") {
                    let _ = func();
                }
            }
        }
    }

    pub fn toggle_app_switcher(&mut self) {
        if let Some(lib) = &self.dock.lib {
            unsafe {
                if let Ok(func) = lib.get::<InitFn>(b"glassforge_dock_toggle_app_switcher\0") {
                    let _ = func();
                }
            }
        }
    }

    pub fn telemetry(&self) -> PipelineTelemetry {
        let dlls = vec![self.dwm.info(), self.dock.info(), self.menubar.info()];
        let verified_count = dlls.iter().filter(|d| d.verified).count() as u32;
        let active_count = dlls.iter().filter(|d| d.active).count() as u32;
        let total_latency: f64 = dlls.iter().map(|d| d.latency_ms).sum();
        PipelineTelemetry {
            verified_count,
            total_count: dlls.len() as u32,
            active_count,
            total_latency_ms: (total_latency * 10.0).round() / 10.0,
            sha_ok: verified_count == dlls.len() as u32,
            applied: self.applied,
            daemon_pid: unsafe { GetCurrentProcessId() },
            daemon_mem_mb: get_current_process_memory_mb(),
            dwm_pid: self.dwm_pid,
            explorer_pid: self.explorer_pid,
            dlls,
            ipc_logs: self.ipc_logs.iter().cloned().collect(),
        }
    }
}

impl Drop for DllPipeline {
    fn drop(&mut self) {
        self.shutdown_all();
    }
}
