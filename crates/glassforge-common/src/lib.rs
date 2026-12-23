#![allow(clippy::missing_safety_doc)]

pub mod dwm;
pub mod graphics;
pub mod icons;
pub mod system;
pub mod taskbar;

use serde::{Deserialize, Serialize};

/// Preset identifiers matching the macOS Tahoe 26 Liquid Glass studio presets.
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

/// System accent color IDs matching macOS Tahoe 26 Appearance settings.
pub const ACCENT_BLUE: u32 = 0;
pub const ACCENT_EMERALD: u32 = 1;
pub const ACCENT_PURPLE: u32 = 2;
pub const ACCENT_PINK: u32 = 3;
pub const ACCENT_AMBER: u32 = 4;
pub const ACCENT_GRAPHITE: u32 = 5;

/// macOS Tahoe 26 Icon & Widget Styles (System Settings -> Appearance).
pub const ICON_STYLE_DEFAULT: u32 = 0;
pub const ICON_STYLE_DARK: u32 = 1;
pub const ICON_STYLE_CLEAR: u32 = 2;
pub const ICON_STYLE_TINTED: u32 = 3;

/// Minimize animation effect IDs.
pub const MIN_EFFECT_MAGIC_LAMP: u32 = 0;
pub const MIN_EFFECT_SCALE: u32 = 1;

/// Minimize easing curve IDs.
pub const EASING_SMOOTHSTEP: u32 = 0;
pub const EASING_QUARTIC: u32 = 1;
pub const EASING_SNAPPY: u32 = 2;

/// Control Center layout styles.
pub const CC_STYLE_MACOS: u32 = 0;
pub const CC_STYLE_TAHOE_MODULAR: u32 = 1;

/// Downloads folder stack presentation modes.
pub const STACK_VIEW_FAN: u32 = 0;
pub const STACK_VIEW_GRID: u32 = 1;
pub const STACK_VIEW_LIST: u32 = 2;

/// Studio preview & desktop wallpaper options.
pub const WALLPAPER_MACOS_MESH: u32 = 0;
pub const WALLPAPER_TAHOE_WAVE: u32 = 1;
pub const WALLPAPER_ALPINE: u32 = 2;

/// Tray icon bitmask flags for `GlassConfig::tray_mask`.
pub const TRAY_BIT_GLASSFORGE: u32 = 1 << 0;
pub const TRAY_BIT_WIFI: u32 = 1 << 1;
pub const TRAY_BIT_VOLUME: u32 = 1 << 2;
pub const TRAY_BIT_SECURITY: u32 = 1 << 3;
pub const TRAY_BIT_ONEDRIVE: u32 = 1 << 4;
pub const TRAY_BIT_BLUETOOTH: u32 = 1 << 5;
pub const TRAY_MASK_DEFAULT: u32 =
    TRAY_BIT_WIFI | TRAY_BIT_VOLUME | TRAY_BIT_BLUETOOTH | TRAY_BIT_GLASSFORGE;

/// Host action callbacks dispatched from companion DLL overlays (Dock / MenuBar / Control Center / Spotlight)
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
pub const HOST_ACTION_OPEN_SPOTLIGHT: u32 = 12;
pub const HOST_ACTION_SET_ICON_STYLE: u32 = 13;
pub const HOST_ACTION_TOGGLE_THEME: u32 = 14;
pub const HOST_ACTION_SET_OPACITY: u32 = 15;
pub const HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT: u32 = 16;
pub const HOST_ACTION_CYCLE_PRESET: u32 = 17;
pub const HOST_ACTION_CYCLE_ICON_STYLE: u32 = 18;
pub const HOST_ACTION_SET_DOCK_POSITION: u32 = 19;
pub const HOST_ACTION_TOGGLE_DOCK_AUTOHIDE: u32 = 20;
pub const HOST_ACTION_OPEN_LAUNCHPAD: u32 = 21;
pub const HOST_ACTION_OPEN_MISSION_CONTROL: u32 = 22;
pub const HOST_ACTION_TOGGLE_STAGE_MANAGER: u32 = 23;
pub const HOST_ACTION_OPEN_ABOUT_MAC: u32 = 24;
pub const HOST_ACTION_TOGGLE_NOTIFICATIONS: u32 = 25;
pub const HOST_ACTION_TILE_WINDOW: u32 = 26;
pub const HOST_ACTION_SET_VOLUME: u32 = 27;
pub const HOST_ACTION_SET_BRIGHTNESS: u32 = 28;
pub const HOST_ACTION_OPEN_APP_SWITCHER: u32 = 29;
pub const HOST_ACTION_SET_CC_STYLE: u32 = 30;
pub const HOST_ACTION_TOGGLE_APPLY_WALLPAPER: u32 = 31;
pub const HOST_ACTION_SET_STACK_VIEW: u32 = 32;
pub const HOST_ACTION_EMPTY_TRASH: u32 = 33;

pub type HostActionCallback = extern "C" fn(action: u32, param: u32);

/// FFI-safe configuration shared across GlassForge.exe and all 3 x64 hook DLLs (ABI v4).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GlassConfig {
    /// 0 = Clear Glass, 1 = Tinted Mist, 2 = Midnight Glass
    pub preset: u32,
    /// Glass blur sigma in px (4..=48)
    pub blur_sigma: u32,
    /// Window & overlay corner radius in px (8..=28)
    pub corner_radius: u32,
    /// Glass tint opacity in percent (20..=85)
    pub opacity_percent: u32,
    /// Enable Liquid Glass Windows DWM hook (0/1)
    pub enable_windows: u32,
    /// Enable Transparent Tahoe Menu Bar (0/1)
    pub enable_menubar: u32,
    /// Enable Tahoe Floating Dock + hide Win11 taskbar (0/1)
    pub enable_dock: u32,
    /// Legacy alias synced with `icon_style == ICON_STYLE_CLEAR` (0/1)
    pub clear_glass_icons: u32,
    /// Master applied flag (0/1)
    pub applied: u32,

    // --- Dock Customization ---
    /// Dock icon base size in px (32..=56)
    pub dock_icon_size: u32,
    /// 0 = Bottom, 1 = Left, 2 = Right
    pub dock_position: u32,
    /// Hover wave magnification enabled (0/1)
    pub dock_magnification: u32,
    /// Hover wave peak scale in percent (110..=175, e.g. 150 => 1.50x)
    pub dock_wave_scale_pct: u32,
    /// Auto-hide dock until cursor hits edge (0/1)
    pub dock_autohide: u32,
    /// 0 = Magic Lamp (Genie), 1 = Scale
    pub minimize_effect: u32,
    /// Minimize duration in ms (240..=800)
    pub minimize_duration_ms: u32,
    /// 0 = Smoothstep, 1 = Quartic, 2 = Snappy
    pub minimize_easing: u32,
    /// Genie mesh subdivisions (16..=64)
    pub genie_mesh_rows: u32,

    // --- Theme & Appearance ---
    /// 0 = Light, 1 = Dark, 2 = Auto
    pub theme_mode: u32,
    /// 0 = Tahoe Blue, 1 = Emerald, 2 = Purple, 3 = Pink, 4 = Amber, 5 = Graphite
    pub accent_color: u32,
    /// Contrast boost / reduce transparency (0/1)
    pub reduce_transparency: u32,
    /// Focus mode toggle (0/1)
    pub focus_mode: u32,

    // --- Fine-Grained DLL Tuning ---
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

    // --- Per-DLL Export Hook Masks (4 bits each) ---
    pub dwm_hook_mask: u32,
    pub dock_hook_mask: u32,
    pub menubar_hook_mask: u32,

    // --- v2.1 / v3.0 Authentic macOS Experience Controls ---
    /// 0 = Default, 1 = Dark, 2 = Clear, 3 = Tinted
    pub icon_style: u32,
    /// 0 = Authentic Frosted macOS Menu Bar (default), 1 = Borderless Transparent Tahoe 26 Bar
    pub menubar_transparent: u32,
    /// 1 = Enable Spotlight button & Ctrl+Alt+Space macOS Spotlight Search
    pub enable_spotlight: u32,
    /// Wallpaper: 0 = macOS Warm Mesh, 1 = Tahoe 26 Wave, 2 = Lake Tahoe Alpine
    pub wallpaper_style: u32,
    /// 0 = Authentic macOS Sequoia Control Center (default), 1 = Tahoe 26 Modular Floating
    pub control_center_style: u32,
    /// 1 = Enable Stage Manager angled left-edge background window strip
    pub stage_manager_enabled: u32,
    /// 1 = Apply selected macOS wallpaper to Windows desktop (restored cleanly on Restore Win11)
    pub apply_wallpaper: u32,
    /// 1 = Show luminous Siri / Intelligence orb in Menu Bar
    pub show_siri_icon: u32,
    /// 0 = Fan (curved macOS arc), 1 = Grid, 2 = List for Downloads folder stack
    pub downloads_stack_view: u32,
    /// 1 = Pin Launchpad icon in Dock
    pub dock_show_launchpad: u32,
    /// 1 = Pin Downloads Folder Stack right of Dock divider
    pub dock_show_downloads: u32,
}

impl Default for GlassConfig {
    fn default() -> Self {
        Self {
            preset: PRESET_CLEAR,
            blur_sigma: 28,
            corner_radius: 20,
            opacity_percent: 58,
            enable_windows: 1,
            enable_menubar: 1,
            enable_dock: 1,
            clear_glass_icons: 0,
            applied: 0,
            dock_icon_size: 46,
            dock_position: DOCK_POS_BOTTOM,
            dock_magnification: 1,
            dock_wave_scale_pct: 150,
            dock_autohide: 0,
            minimize_effect: MIN_EFFECT_MAGIC_LAMP,
            minimize_duration_ms: 440,
            minimize_easing: EASING_SMOOTHSTEP,
            genie_mesh_rows: 40,
            theme_mode: THEME_LIGHT,
            accent_color: ACCENT_BLUE,
            reduce_transparency: 0,
            focus_mode: 0,
            kawase_passes: 4,
            specular_rim_pct: 68,
            menubar_blur: 28,
            tray_icon_spacing: 10,
            tray_mask: TRAY_MASK_DEFAULT,
            tray_monochrome: 1,
            tray_auto_collapse: 1,
            display_brightness: 88,
            dwm_hook_mask: 0b1111,
            dock_hook_mask: 0b1111,
            menubar_hook_mask: 0b1111,
            icon_style: ICON_STYLE_DEFAULT,
            menubar_transparent: 0,
            enable_spotlight: 1,
            wallpaper_style: WALLPAPER_MACOS_MESH,
            control_center_style: CC_STYLE_MACOS,
            stage_manager_enabled: 0,
            apply_wallpaper: 0,
            show_siri_icon: 1,
            downloads_stack_view: STACK_VIEW_FAN,
            dock_show_launchpad: 1,
            dock_show_downloads: 1,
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
        self.corner_radius = self.corner_radius.clamp(8, 28);
        self.opacity_percent = self.opacity_percent.clamp(20, 85);
        self.dock_icon_size = self.dock_icon_size.clamp(32, 56);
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
        self.icon_style = self.icon_style.min(ICON_STYLE_TINTED);
        self.clear_glass_icons = u32::from(self.icon_style == ICON_STYLE_CLEAR);
        self.menubar_transparent = u32::from(self.menubar_transparent != 0);
        self.enable_spotlight = u32::from(self.enable_spotlight != 0);
        self.wallpaper_style = self.wallpaper_style.min(WALLPAPER_ALPINE);
        self.control_center_style = self.control_center_style.min(CC_STYLE_TAHOE_MODULAR);
        self.stage_manager_enabled = u32::from(self.stage_manager_enabled != 0);
        self.apply_wallpaper = u32::from(self.apply_wallpaper != 0);
        self.show_siri_icon = u32::from(self.show_siri_icon != 0);
        self.downloads_stack_view = self.downloads_stack_view.min(STACK_VIEW_LIST);
        self.dock_show_launchpad = u32::from(self.dock_show_launchpad != 0);
        self.dock_show_downloads = u32::from(self.dock_show_downloads != 0);
    }

    pub fn palette(&self) -> TahoePalette {
        match self.preset {
            PRESET_TINTED => TahoePalette {
                label: "Tinted Mist",
                r: 224,
                g: 238,
                b: 250,
                is_dark: false,
                default_blur: 32,
                default_opacity: 68,
                dwm_border_bgr: 0x00F0DFC8,
                dwm_caption_bgr: 0x00FAEEE0,
            },
            PRESET_MIDNIGHT => TahoePalette {
                label: "Midnight Glass",
                r: 18,
                g: 22,
                b: 28,
                is_dark: true,
                default_blur: 24,
                default_opacity: 72,
                dwm_border_bgr: 0x006A5A4E,
                dwm_caption_bgr: 0x001C1612,
            },
            _ => TahoePalette {
                label: "Clear Glass",
                r: 246,
                g: 250,
                b: 255,
                is_dark: false,
                default_blur: 28,
                default_opacity: 58,
                dwm_border_bgr: 0x00FAF4EE,
                dwm_caption_bgr: 0x00FFFAF6,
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
            (18, 22, 28)
        } else {
            let p = self.palette();
            if p.is_dark {
                (246, 250, 255)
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

    /// Returns `(r, g, b)` for the active macOS Tahoe 26 System Accent color.
    pub fn accent_rgb(&self) -> (u8, u8, u8) {
        match self.accent_color {
            ACCENT_EMERALD => (0, 125, 62),    // #007D3E Tahoe Emerald
            ACCENT_PURPLE => (175, 82, 222),   // #AF52DE Sierra Purple
            ACCENT_PINK => (255, 45, 85),      // #FF2D55 Rose Pink
            ACCENT_AMBER => (255, 122, 0),     // #FF7A00 Sunset Orange
            ACCENT_GRAPHITE => (99, 99, 102),  // #636366 Graphite
            _ => (0, 122, 255),                // #007AFF Tahoe Blue
        }
    }

    /// Returns normalized Direct2D `(r, g, b)` accent color adapted for light/dark glass contrast.
    pub fn accent_rgb_f(&self, on_dark: bool) -> (f32, f32, f32) {
        if on_dark {
            match self.accent_color {
                ACCENT_EMERALD => (0.19, 0.82, 0.35),   // #30D158
                ACCENT_PURPLE => (0.75, 0.35, 0.95),    // #BF5AF2
                ACCENT_PINK => (1.0, 0.22, 0.37),       // #FF375F
                ACCENT_AMBER => (1.0, 0.62, 0.04),      // #FF9F0A
                ACCENT_GRAPHITE => (0.68, 0.70, 0.74),  // Luminous Graphite
                _ => (0.25, 0.61, 1.0),                 // #409CFF Tahoe Sky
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
            ACCENT_EMERALD => "emerald",
            ACCENT_PURPLE => "purple",
            ACCENT_PINK => "pink",
            ACCENT_AMBER => "amber",
            ACCENT_GRAPHITE => "graphite",
            _ => "blue",
        }
    }

    pub fn accent_from_key(key: &str) -> u32 {
        match key {
            "emerald" => ACCENT_EMERALD,
            "purple" => ACCENT_PURPLE,
            "pink" | "berry" => ACCENT_PINK,
            "amber" | "orange" => ACCENT_AMBER,
            "graphite" => ACCENT_GRAPHITE,
            _ => ACCENT_BLUE,
        }
    }

    pub fn icon_style_key(&self) -> &'static str {
        match self.icon_style {
            ICON_STYLE_DARK => "dark",
            ICON_STYLE_CLEAR => "clear",
            ICON_STYLE_TINTED => "tinted",
            _ => "default",
        }
    }

    pub fn icon_style_from_key(key: &str) -> u32 {
        match key {
            "dark" => ICON_STYLE_DARK,
            "clear" => ICON_STYLE_CLEAR,
            "tinted" => ICON_STYLE_TINTED,
            _ => ICON_STYLE_DEFAULT,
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
            .clamp(12.0, 232.0) as u32;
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

pub const GLASSFORGE_API_VERSION: u32 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_matches_macos_spec() {
        let cfg = GlassConfig::default();
        assert_eq!(cfg.preset, PRESET_CLEAR);
        assert_eq!(cfg.blur_sigma, 28);
        assert_eq!(cfg.corner_radius, 20);
        assert_eq!(cfg.opacity_percent, 58);
        assert_eq!(cfg.dock_icon_size, 46);
        assert_eq!(cfg.dock_position, DOCK_POS_BOTTOM);
        assert_eq!(cfg.dock_wave_scale_pct, 150);
        assert_eq!(cfg.dock_autohide, 0);
        assert_eq!(cfg.accent_color, ACCENT_BLUE);
        assert_eq!(cfg.icon_style, ICON_STYLE_DEFAULT);
        assert_eq!(cfg.menubar_transparent, 0);
        assert_eq!(cfg.enable_spotlight, 1);
        assert_eq!(cfg.control_center_style, CC_STYLE_MACOS);
        assert_eq!(cfg.wallpaper_style, WALLPAPER_MACOS_MESH);
        assert_eq!(cfg.dock_show_launchpad, 1);
        assert_eq!(cfg.dock_show_downloads, 1);
        assert_eq!(cfg.tray_mask.count_ones(), 4);
    }

    #[test]
    fn preset_accent_and_icon_style_roundtrip() {
        for (key, id) in [
            ("clear", PRESET_CLEAR),
            ("tinted", PRESET_TINTED),
            ("midnight", PRESET_MIDNIGHT),
        ] {
            assert_eq!(GlassConfig::preset_from_key(key), id);
        }
        for (key, id) in [
            ("blue", ACCENT_BLUE),
            ("emerald", ACCENT_EMERALD),
            ("purple", ACCENT_PURPLE),
            ("pink", ACCENT_PINK),
            ("amber", ACCENT_AMBER),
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
            assert!((cfg.overlay_acrylic_abgr(0.75) >> 24) >= 12);
        }
        for (key, id) in [
            ("default", ICON_STYLE_DEFAULT),
            ("dark", ICON_STYLE_DARK),
            ("clear", ICON_STYLE_CLEAR),
            ("tinted", ICON_STYLE_TINTED),
        ] {
            assert_eq!(GlassConfig::icon_style_from_key(key), id);
            let mut cfg = GlassConfig {
                icon_style: id,
                ..Default::default()
            };
            cfg.clamp_all();
            assert_eq!(cfg.icon_style_key(), key);
            assert_eq!(cfg.clear_glass_icons, u32::from(id == ICON_STYLE_CLEAR));
        }
    }
}
