use std::fs;
use std::path::PathBuf;

use glassforge_common::GlassConfig;
use serde::{Deserialize, Serialize};

const CONFIG_SCHEMA_VERSION: u32 = 3;

#[derive(Serialize, Deserialize)]
struct StoredConfig {
    #[serde(default)]
    schema_version: u32,
    #[serde(flatten)]
    config: GlassConfig,
}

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
    let Ok(stored) = serde_json::from_str::<StoredConfig>(&raw) else {
        return GlassConfig::default();
    };
    // Upgrading from v2.x (schema_version < 3): cleanly adopt authentic v3.0 macOS defaults
    if stored.schema_version < CONFIG_SCHEMA_VERSION {
        let defaults = GlassConfig::default();
        save_config(&defaults);
        return defaults;
    }
    let mut cfg = stored.config;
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
    let stored = StoredConfig {
        schema_version: CONFIG_SCHEMA_VERSION,
        config: *cfg,
    };
    if let Ok(json) = serde_json::to_string_pretty(&stored) {
        let _ = fs::write(path, json);
    }
}
