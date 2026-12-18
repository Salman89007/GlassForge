use std::fs;
use std::path::PathBuf;

use glassforge_common::GlassConfig;

fn config_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").map(PathBuf::from)?;
    Some(base.join("GlassForge").join("config.json"))
}

pub fn load_config() -> GlassConfig {
    let Some(path) = config_path() else {
        return GlassConfig::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return GlassConfig::default();
    };
    let mut cfg: GlassConfig = serde_json::from_str(&raw).unwrap_or_default();
    cfg.clamp_all();
    cfg
}

pub fn save_config(cfg: &GlassConfig) {
    let Some(path) = config_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(path, json);
    }
}
