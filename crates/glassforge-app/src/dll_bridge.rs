use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use glassforge_common::{
    GlassConfig, HookStatus, HostActionCallback, GLASSFORGE_API_VERSION,
};
use libloading::Library;
use serde::Serialize;
use sha2::{Digest, Sha256};

type InitFn = unsafe extern "C" fn() -> u32;
type SetCallbackFn = unsafe extern "C" fn(HostActionCallback) -> u32;
type ApplyFn = unsafe extern "C" fn(*const GlassConfig) -> u32;
type RestoreFn = unsafe extern "C" fn() -> u32;
type StatusFn = unsafe extern "C" fn(*mut HookStatus) -> u32;

#[derive(Debug, Clone, Serialize)]
pub struct DllInfo {
    pub name: String,
    pub loaded: bool,
    pub verified: bool,
    pub sha256_short: String,
    pub latency_ms: f64,
    pub active: bool,
    pub hooked_count: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct PipelineTelemetry {
    pub verified_count: u32,
    pub total_count: u32,
    pub total_latency_ms: f64,
    pub sha_ok: bool,
    pub applied: bool,
    pub dlls: Vec<DllInfo>,
}

struct LoadedModule {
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
    fn new(name: &'static str, prefix: &'static str, has_callback: bool) -> Self {
        Self {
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
        DllInfo {
            name: self.name.to_string(),
            loaded: self.lib.is_some(),
            verified: self.verified,
            sha256_short: self.sha256_short.clone(),
            latency_ms: (reported_ms * 10.0).round() / 10.0,
            active: st.active != 0,
            hooked_count: st.hooked_count,
        }
    }
}

/// Manages the sequential Rust x64 hook DLL pipeline (`dwm_glass.dll`, `tahoe_dock.dll`, `menubar_hook.dll`).
pub struct DllPipeline {
    dwm: LoadedModule,
    dock: LoadedModule,
    menubar: LoadedModule,
    callback: Option<HostActionCallback>,
    applied: bool,
}

impl DllPipeline {
    pub fn new(callback: Option<HostActionCallback>) -> Self {
        let mut pipe = Self {
            dwm: LoadedModule::new("dwm_glass.dll", "glassforge_dwm", false),
            dock: LoadedModule::new("tahoe_dock.dll", "glassforge_dock", true),
            menubar: LoadedModule::new("menubar_hook.dll", "glassforge_menubar", true),
            callback,
            applied: false,
        };
        pipe.verify_all();
        pipe
    }

    pub fn verify_all(&mut self) -> PipelineTelemetry {
        self.dwm.load_and_verify(self.callback);
        self.dock.load_and_verify(self.callback);
        self.menubar.load_and_verify(self.callback);
        self.telemetry()
    }

    pub fn apply(&mut self, cfg: &GlassConfig) -> PipelineTelemetry {
        let mut active_cfg = *cfg;
        active_cfg.applied = 1;
        self.applied = true;
        // Apply sequentially: DWM compositor -> Transparent Menu Bar -> Floating Dock + Taskbar Hider
        self.dwm.apply(&active_cfg);
        self.menubar.apply(&active_cfg);
        self.dock.apply(&active_cfg);
        self.telemetry()
    }

    pub fn update_if_applied(&mut self, cfg: &GlassConfig) -> PipelineTelemetry {
        if self.applied {
            self.apply(cfg)
        } else {
            self.telemetry()
        }
    }

    pub fn restore_all(&mut self) -> PipelineTelemetry {
        self.applied = false;
        // Restore in reverse order so Windows 11 taskbar returns cleanly first
        self.dock.restore();
        self.menubar.restore();
        self.dwm.restore();
        self.telemetry()
    }

    pub fn shutdown_all(&mut self) {
        self.applied = false;
        self.dock.shutdown();
        self.menubar.shutdown();
        self.dwm.shutdown();
    }

    pub fn is_applied(&self) -> bool {
        self.applied
    }

    pub fn telemetry(&self) -> PipelineTelemetry {
        let dlls = vec![self.dwm.info(), self.dock.info(), self.menubar.info()];
        let verified_count = dlls.iter().filter(|d| d.verified).count() as u32;
        let total_latency: f64 = dlls.iter().map(|d| d.latency_ms).sum();
        PipelineTelemetry {
            verified_count,
            total_count: dlls.len() as u32,
            total_latency_ms: (total_latency * 10.0).round() / 10.0,
            sha_ok: verified_count == dlls.len() as u32,
            applied: self.applied,
            dlls,
        }
    }
}

impl Drop for DllPipeline {
    fn drop(&mut self) {
        self.shutdown_all();
    }
}
