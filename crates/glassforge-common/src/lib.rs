#![allow(clippy::missing_safety_doc)]

pub mod dwm;
pub mod graphics;
pub mod taskbar;

use serde::{Deserialize, Serialize};

/// Preset identifiers matching the GlassForge Tahoe Liquid Glass studio presets.
pub const PRESET_CLEAR: u32 = 0;
pub const PRESET_TINTED: u32 = 1;
pub const PRESET_MIDNIGHT: u32 = 2;

/// Dock edge positions.
pub const DOCK_POS_BOTTOM: u32 = 0;
pub const DOCK_POS_LEFT: u32 = 1;
pub const DOCK_POS_RIGHT: u32 = 2;

/// Appearance modes.
pub const THEME_LIGHT: u32 = 0;
pub const THEME_DARK: u32 = 1;
pub const THEME_AUTO: u32 = 2;

/// System accent color IDs.
pub const ACCENT_EMERALD: u32 = 0;
pub const ACCENT_AMBER: u32 = 1;
pub const ACCENT_BERRY: u32 = 2;
pub const ACCENT_GRAPHITE: u32 = 3;

/// Minimize animation effect IDs.
pub const MIN_EFFECT_MAGIC_LAMP: u32 = 0;
pub const MIN_EFFECT_SCALE: u32 = 1;

/// Minimize easing curve IDs.
pub const EASING_SMOOTHSTEP: u32 = 0;
pub const EASING_QUARTIC: u32 = 1;
pub const EASING_SNAPPY: u32 = 2;

/// Tray icon bitmask flags for `GlassConfig::tray_mask`.
pub const TRAY_BIT_GLASSFORGE: u32 = 1 << 0;
pub const TRAY_BIT_WIFI: u32 = 1 << 1;
pub const TRAY_BIT_VOLUME: u32 = 1 << 2;
pub const TRAY_BIT_SECURITY: u32 = 1 << 3;
pub const TRAY_BIT_ONEDRIVE: u32 = 1 << 4;
pub const TRAY_BIT_BLUETOOTH: u32 = 1 << 5;
pub const TRAY_MASK_DEFAULT: u32 =
    TRAY_BIT_GLASSFORGE | TRAY_BIT_WIFI | TRAY_BIT_VOLUME | TRAY_BIT_SECURITY;

/// Host action callbacks dispatched from companion DLL overlays (Dock / MenuBar / Control Center)
/// back to the main GlassForge.exe orchestrator.
pub const HOST_ACTION_OPEN_STUDIO: u32 = 1;
pub const HOST_ACTION_RESTORE_SHELL: u32 = 2;
pub const HOST_ACTION_QUIT_APP: u32 = 3;
pub const HOST_ACTION_SET_PRESET: u32 = 4;
pub const HOST_ACTION_SET_BLUR: u32 = 5;
pub const HOST_ACTION_TOGGLE_CLEAR_ICONS: u32 = 6;
pub const HOST_ACTION_TOGGLE_WINDOWS: u32 = 7;
pub const HOST_ACTION_TOGGLE_DOCK: u32 = 8;
pub const HOST_ACTION_TOGGLE_MENUBAR: u32 = 9;
pub const HOST_ACTION_TOGGLE_FOCUS: u32 = 10;
pub const HOST_ACTION_OPEN_TRAY_MANAGER: u32 = 11;

pub type HostActionCallback = extern "C" fn(action: u32, param: u32);

/// FFI-safe configuration shared across GlassForge.exe and all 3 x64 hook DLLs (ABI v2).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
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

    // --- v2.0 Dock Customization ---
    /// Dock icon base size in px (32..=52)
    pub dock_icon_size: u32,
    /// 0 = Bottom, 1 = Left, 2 = Right
    pub dock_position: u32,
    /// Hover wave magnification enabled (0/1)
    pub dock_magnification: u32,
    /// Hover wave peak scale in percent (110..=175, e.g. 148 => 1.48x)
    pub dock_wave_scale_pct: u32,
    /// Auto-hide dock until cursor hits edge (0/1)
    pub dock_autohide: u32,
    /// 0 = Magic Lamp, 1 = Scale
    pub minimize_effect: u32,
    /// Minimize duration in ms (240..=800)
    pub minimize_duration_ms: u32,
    /// 0 = Smoothstep, 1 = Quartic, 2 = Snappy
    pub minimize_easing: u32,
    /// Genie mesh subdivisions (16..=64)
    pub genie_mesh_rows: u32,

    // --- v2.0 Theme & Appearance ---
    /// 0 = Light, 1 = Dark, 2 = Auto
    pub theme_mode: u32,
    /// 0 = Emerald, 1 = Amber, 2 = Berry, 3 = Graphite
    pub accent_color: u32,
    /// Contrast boost / reduce transparency (0/1)
    pub reduce_transparency: u32,
    /// Focus mode toggle (0/1)
    pub focus_mode: u32,

    // --- v2.0 Fine-Grained DLL Tuning ---
    /// Kawase blur passes (1..=8)
    pub kawase_passes: u32,
    /// Specular rim highlight intensity (0..=100)
    pub specular_rim_pct: u32,
    /// Menu bar blur radius (12..=48)
    pub menubar_blur: u32,
    /// Menu bar tray icon spacing in px (4..=16)
    pub tray_icon_spacing: u32,
    /// 6-bit mask controlling bridged system tray icons
    pub tray_mask: u32,
    /// Monochrome tray icons (0/1)
    pub tray_monochrome: u32,
    /// Auto-collapse overflow tray icons (0/1)
    pub tray_auto_collapse: u32,
    /// Display brightness indicator (20..=100)
    pub display_brightness: u32,

    // --- v2.0 Per-DLL Export Hook Masks (4 bits each) ---
    pub dwm_hook_mask: u32,
    pub dock_hook_mask: u32,
    pub menubar_hook_mask: u32,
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
            dock_icon_size: 40,
            dock_position: DOCK_POS_BOTTOM,
            dock_magnification: 1,
            dock_wave_scale_pct: 148,
            dock_autohide: 1,
            minimize_effect: MIN_EFFECT_MAGIC_LAMP,
            minimize_duration_ms: 460,
            minimize_easing: EASING_SMOOTHSTEP,
            genie_mesh_rows: 36,
            theme_mode: THEME_LIGHT,
            accent_color: ACCENT_EMERALD,
            reduce_transparency: 0,
            focus_mode: 0,
            kawase_passes: 4,
            specular_rim_pct: 55,
            menubar_blur: 28,
            tray_icon_spacing: 10,
            tray_mask: TRAY_MASK_DEFAULT,
            tray_monochrome: 1,
            tray_auto_collapse: 1,
            display_brightness: 85,
            dwm_hook_mask: 0b1111,
            dock_hook_mask: 0b1111,
            menubar_hook_mask: 0b1111,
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
    pub fn clamp_all(&mut self) {
        self.preset = self.preset.min(PRESET_MIDNIGHT);
        self.blur_sigma = self.blur_sigma.clamp(4, 48);
        self.corner_radius = self.corner_radius.clamp(8, 24);
        self.opacity_percent = self.opacity_percent.clamp(20, 85);
        self.dock_icon_size = self.dock_icon_size.clamp(32, 52);
        self.dock_position = self.dock_position.min(DOCK_POS_RIGHT);
        self.dock_wave_scale_pct = self.dock_wave_scale_pct.clamp(110, 175);
        self.minimize_effect = self.minimize_effect.min(MIN_EFFECT_SCALE);
        self.minimize_duration_ms = self.minimize_duration_ms.clamp(240, 800);
        self.minimize_easing = self.minimize_easing.min(EASING_SNAPPY);
        self.genie_mesh_rows = self.genie_mesh_rows.clamp(16, 64);
        self.theme_mode = self.theme_mode.min(THEME_AUTO);
        self.accent_color = self.accent_color.min(ACCENT_GRAPHITE);
        self.kawase_passes = self.kawase_passes.clamp(1, 8);
        self.specular_rim_pct = self.specular_rim_pct.clamp(0, 100);
        self.menubar_blur = self.menubar_blur.clamp(12, 48);
        self.tray_icon_spacing = self.tray_icon_spacing.clamp(4, 16);
        self.tray_mask &= 0b11_1111;
        self.display_brightness = self.display_brightness.clamp(20, 100);
        self.dwm_hook_mask &= 0b1111;
        self.dock_hook_mask &= 0b1111;
        self.menubar_hook_mask &= 0b1111;
    }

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

    /// Resolves effective dark/light glass state from `theme_mode` and active `preset`.
    pub fn effective_is_dark(&self) -> bool {
        match self.theme_mode {
            THEME_DARK => true,
            THEME_LIGHT => false,
            _ => self.palette().is_dark,
        }
    }

    /// Resolves effective RGB surface tint respecting `theme_mode`.
    pub fn effective_rgb(&self) -> (u8, u8, u8) {
        if self.effective_is_dark() {
            (17, 20, 21)
        } else {
            let p = self.palette();
            if p.is_dark {
                (248, 249, 250)
            } else {
                (p.r, p.g, p.b)
            }
        }
    }

    /// Resolves effective opacity percent respecting `reduce_transparency`.
    pub fn effective_opacity_percent(&self) -> u32 {
        if self.reduce_transparency != 0 {
            self.opacity_percent.max(88)
        } else {
            self.opacity_percent
        }
    }

    /// Returns `(r, g, b)` for the active System Accent color.
    pub fn accent_rgb(&self) -> (u8, u8, u8) {
        match self.accent_color {
            ACCENT_AMBER => (172, 52, 0),    // #AC3400 Burnt Amber
            ACCENT_BERRY => (151, 52, 74),   // #97344A Sierra Berry
            ACCENT_GRAPHITE => (46, 49, 50), // #2E3132 Graphite
            _ => (0, 101, 44),               // #00652C Tahoe Emerald
        }
    }

    /// Returns normalized Direct2D `(r, g, b)` accent color adapted for light/dark glass contrast.
    pub fn accent_rgb_f(&self, on_dark: bool) -> (f32, f32, f32) {
        if on_dark {
            match self.accent_color {
                ACCENT_AMBER => (1.0, 0.71, 0.62),      // #FFB59D
                ACCENT_BERRY => (1.0, 0.70, 0.74),      // #FFB2BD
                ACCENT_GRAPHITE => (0.78, 0.80, 0.81),  // Luminous graphite
                _ => (0.47, 0.86, 0.55),                // #79DB8D
            }
        } else {
            let (r, g, b) = self.accent_rgb();
            (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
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

    pub fn dock_pos_key(&self) -> &'static str {
        match self.dock_position {
            DOCK_POS_LEFT => "left",
            DOCK_POS_RIGHT => "right",
            _ => "bottom",
        }
    }

    pub fn dock_pos_from_key(key: &str) -> u32 {
        match key {
            "left" => DOCK_POS_LEFT,
            "right" => DOCK_POS_RIGHT,
            _ => DOCK_POS_BOTTOM,
        }
    }

    pub fn theme_mode_key(&self) -> &'static str {
        match self.theme_mode {
            THEME_DARK => "dark",
            THEME_AUTO => "auto",
            _ => "light",
        }
    }

    pub fn theme_mode_from_key(key: &str) -> u32 {
        match key {
            "dark" => THEME_DARK,
            "auto" => THEME_AUTO,
            _ => THEME_LIGHT,
        }
    }

    pub fn accent_key(&self) -> &'static str {
        match self.accent_color {
            ACCENT_AMBER => "amber",
            ACCENT_BERRY => "berry",
            ACCENT_GRAPHITE => "graphite",
            _ => "emerald",
        }
    }

    pub fn accent_from_key(key: &str) -> u32 {
        match key {
            "amber" => ACCENT_AMBER,
            "berry" => ACCENT_BERRY,
            "graphite" => ACCENT_GRAPHITE,
            _ => ACCENT_EMERALD,
        }
    }

    pub fn minimize_effect_key(&self) -> &'static str {
        match self.minimize_effect {
            MIN_EFFECT_SCALE => "scale",
            _ => "magic-lamp",
        }
    }

    pub fn minimize_effect_from_key(key: &str) -> u32 {
        match key {
            "scale" => MIN_EFFECT_SCALE,
            _ => MIN_EFFECT_MAGIC_LAMP,
        }
    }

    pub fn easing_key(&self) -> &'static str {
        match self.minimize_easing {
            EASING_QUARTIC => "quartic",
            EASING_SNAPPY => "snappy",
            _ => "smoothstep",
        }
    }

    pub fn easing_from_key(key: &str) -> u32 {
        match key {
            "quartic" => EASING_QUARTIC,
            "snappy" => EASING_SNAPPY,
            _ => EASING_SMOOTHSTEP,
        }
    }

    /// Computes Win32 `0xAABBGGRR` acrylic gradient tint color for overlays.
    pub fn overlay_acrylic_abgr(&self, alpha_scale: f32) -> u32 {
        let (r, g, b) = self.effective_rgb();
        let eff_opacity = self.effective_opacity_percent();
        let raw_alpha = ((eff_opacity as f32 / 100.0) * 255.0 * alpha_scale)
            .round()
            .clamp(18.0, 238.0) as u32;
        (raw_alpha << 24) | ((b as u32) << 16) | ((g as u32) << 8) | (r as u32)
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

pub const GLASSFORGE_API_VERSION: u32 = 2;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_matches_tahoe_v2_spec() {
        let cfg = GlassConfig::default();
        assert_eq!(cfg.preset, PRESET_CLEAR);
        assert_eq!(cfg.blur_sigma, 28);
        assert_eq!(cfg.corner_radius, 16);
        assert_eq!(cfg.opacity_percent, 64);
        assert_eq!(cfg.dock_icon_size, 40);
        assert_eq!(cfg.dock_position, DOCK_POS_BOTTOM);
        assert_eq!(cfg.dock_wave_scale_pct, 148);
        assert_eq!(cfg.minimize_duration_ms, 460);
        assert_eq!(cfg.kawase_passes, 4);
        assert_eq!(cfg.specular_rim_pct, 55);
        assert_eq!(cfg.tray_mask.count_ones(), 4);
    }

    #[test]
    fn preset_theme_and_accent_roundtrip() {
        for (key, id) in [
            ("clear", PRESET_CLEAR),
            ("tinted", PRESET_TINTED),
            ("midnight", PRESET_MIDNIGHT),
        ] {
            assert_eq!(GlassConfig::preset_from_key(key), id);
        }
        for (key, id) in [
            ("emerald", ACCENT_EMERALD),
            ("amber", ACCENT_AMBER),
            ("berry", ACCENT_BERRY),
            ("graphite", ACCENT_GRAPHITE),
        ] {
            assert_eq!(GlassConfig::accent_from_key(key), id);
            let cfg = GlassConfig {
                accent_color: id,
                reduce_transparency: 1,
                ..Default::default()
            };
            assert_eq!(cfg.accent_key(), key);
            assert!(cfg.effective_opacity_percent() >= 88);
            assert!((cfg.overlay_acrylic_abgr(0.75) >> 24) >= 18);
        }
    }
}
