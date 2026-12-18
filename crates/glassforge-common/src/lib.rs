#![allow(clippy::missing_safety_doc)]

pub mod dwm;
pub mod graphics;
pub mod taskbar;

use serde::{Deserialize, Serialize};

/// Preset identifiers matching the GlassForge Tahoe Liquid Glass studio presets.
pub const PRESET_CLEAR: u32 = 0;
pub const PRESET_TINTED: u32 = 1;
pub const PRESET_MIDNIGHT: u32 = 2;

/// Host action callbacks dispatched from companion DLL overlays (Dock / MenuBar / Control Center)
/// back to the main GlassForge.exe orchestrator.
pub const HOST_ACTION_OPEN_STUDIO: u32 = 1;
pub const HOST_ACTION_RESTORE_SHELL: u32 = 2;
pub const HOST_ACTION_QUIT_APP: u32 = 3;
pub const HOST_ACTION_SET_PRESET: u32 = 4;
pub const HOST_ACTION_SET_BLUR: u32 = 5;
pub const HOST_ACTION_TOGGLE_CLEAR_ICONS: u32 = 6;

pub type HostActionCallback = extern "C" fn(action: u32, param: u32);

/// FFI-safe configuration shared across GlassForge.exe and all 3 x64 hook DLLs.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlassConfig {
    /// 0 = Clear Glass, 1 = Tinted Mist, 2 = Midnight Glass
    pub preset: u32,
    /// Glass blur sigma in px (4..=48)
    pub blur_sigma: u32,
    /// Window & overlay corner radius in px (8..=24)
    pub corner_radius: u32,
    /// Glass tint opacity in percent (20..=85)
    pub opacity_percent: u32,
    /// Enable Liquid Glass Windows DWM hook (0/1)
    pub enable_windows: u32,
    /// Enable Transparent Tahoe Menu Bar (0/1)
    pub enable_menubar: u32,
    /// Enable Tahoe Floating Dock + hide Win11 taskbar (0/1)
    pub enable_dock: u32,
    /// Enable Clear Glass App Icons style on dock (0/1)
    pub clear_glass_icons: u32,
    /// Master applied flag (0/1)
    pub applied: u32,
}

impl Default for GlassConfig {
    fn default() -> Self {
        Self {
            preset: PRESET_CLEAR,
            blur_sigma: 28,
            corner_radius: 16,
            opacity_percent: 64,
            enable_windows: 1,
            enable_menubar: 1,
            enable_dock: 1,
            clear_glass_icons: 1,
            applied: 0,
        }
    }
}

/// Palette resolved from the active Tahoe preset.
#[derive(Debug, Clone, Copy)]
pub struct TahoePalette {
    pub label: &'static str,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub is_dark: bool,
    pub default_blur: u32,
    pub default_opacity: u32,
    /// DWM border color in 0x00BBGGRR format
    pub dwm_border_bgr: u32,
    /// DWM caption tint in 0x00BBGGRR format
    pub dwm_caption_bgr: u32,
}

impl GlassConfig {
    pub fn palette(&self) -> TahoePalette {
        match self.preset {
            PRESET_TINTED => TahoePalette {
                label: "Tinted Mist",
                r: 218,
                g: 230,
                b: 215,
                is_dark: false,
                default_blur: 32,
                default_opacity: 70,
                dwm_border_bgr: 0x00C6DEC2,
                dwm_caption_bgr: 0x00DAE6D7,
            },
            PRESET_MIDNIGHT => TahoePalette {
                label: "Midnight Glass",
                r: 17,
                g: 20,
                b: 21,
                is_dark: true,
                default_blur: 24,
                default_opacity: 74,
                dwm_border_bgr: 0x00525954,
                dwm_caption_bgr: 0x00151411,
            },
            _ => TahoePalette {
                label: "Clear Glass",
                r: 248,
                g: 249,
                b: 250,
                is_dark: false,
                default_blur: 28,
                default_opacity: 64,
                dwm_border_bgr: 0x00EEF1F3,
                dwm_caption_bgr: 0x00FAF9F8,
            },
        }
    }

    pub fn preset_key(&self) -> &'static str {
        match self.preset {
            PRESET_TINTED => "tinted",
            PRESET_MIDNIGHT => "midnight",
            _ => "clear",
        }
    }

    pub fn preset_from_key(key: &str) -> u32 {
        match key {
            "tinted" => PRESET_TINTED,
            "midnight" => PRESET_MIDNIGHT,
            _ => PRESET_CLEAR,
        }
    }

    /// Computes Win32 `0xAABBGGRR` acrylic gradient tint color for overlays.
    pub fn overlay_acrylic_abgr(&self, alpha_scale: f32) -> u32 {
        let pal = self.palette();
        let raw_alpha = ((self.opacity_percent as f32 / 100.0) * 255.0 * alpha_scale)
            .round()
            .clamp(18.0, 228.0) as u32;
        (raw_alpha << 24) | ((pal.b as u32) << 16) | ((pal.g as u32) << 8) | (pal.r as u32)
    }
}

/// FFI-safe runtime status returned by each hook DLL.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct HookStatus {
    pub active: u32,
    pub hooked_count: u32,
    pub last_latency_us: u32,
    pub api_version: u32,
}

pub const GLASSFORGE_API_VERSION: u32 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_matches_tahoe_spec() {
        let cfg = GlassConfig::default();
        assert_eq!(cfg.preset, PRESET_CLEAR);
        assert_eq!(cfg.blur_sigma, 28);
        assert_eq!(cfg.corner_radius, 16);
        assert_eq!(cfg.opacity_percent, 64);
        assert_eq!(cfg.enable_windows, 1);
        assert_eq!(cfg.enable_menubar, 1);
        assert_eq!(cfg.enable_dock, 1);
        assert_eq!(cfg.clear_glass_icons, 1);
    }

    #[test]
    fn preset_roundtrip_and_palettes() {
        for (key, id, dark) in [
            ("clear", PRESET_CLEAR, false),
            ("tinted", PRESET_TINTED, false),
            ("midnight", PRESET_MIDNIGHT, true),
        ] {
            assert_eq!(GlassConfig::preset_from_key(key), id);
            let cfg = GlassConfig {
                preset: id,
                ..Default::default()
            };
            assert_eq!(cfg.preset_key(), key);
            assert_eq!(cfg.palette().is_dark, dark);
            let abgr = cfg.overlay_acrylic_abgr(0.75);
            assert!((abgr >> 24) >= 18);
        }
    }
}

