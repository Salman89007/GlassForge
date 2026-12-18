use std::ffi::c_void;
use std::mem::size_of;

use windows::core::{s, w};
use windows::Win32::Foundation::{BOOL, HWND};
use windows::Win32::Graphics::Dwm::{
    DwmExtendFrameIntoClientArea, DwmGetWindowAttribute, DwmSetWindowAttribute,
    DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_CLOAKED, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT, DWMWCP_ROUND,
    DWMWCP_ROUNDSMALL, DWM_SYSTEMBACKDROP_TYPE, DWM_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::UI::Controls::MARGINS;

use crate::GlassConfig;

const DWMWA_COLOR_DEFAULT: u32 = 0xFFFF_FFFF;
const DWMWA_COLOR_NONE: u32 = 0xFFFF_FFFE;

const WCA_ACCENT_POLICY: u32 = 19;
const ACCENT_DISABLED: u32 = 0;
const ACCENT_ENABLE_BLURBEHIND: u32 = 3;
const ACCENT_ENABLE_ACRYLICBLURBEHIND: u32 = 4;

#[repr(C)]
struct AccentPolicy {
    accent_state: u32,
    accent_flags: u32,
    gradient_color: u32,
    animation_id: u32,
}

#[repr(C)]
struct WindowCompositionAttribData {
    attrib: u32,
    pv_data: *mut c_void,
    cb_data: usize,
}

type SetWindowCompositionAttributeFn =
    unsafe extern "system" fn(HWND, *mut WindowCompositionAttribData) -> BOOL;

fn set_window_composition_attribute(hwnd: HWND, policy: &mut AccentPolicy) -> bool {
    unsafe {
        let Ok(user32) = GetModuleHandleW(w!("user32.dll")) else {
            return false;
        };
        let Some(proc_addr) = GetProcAddress(user32, s!("SetWindowCompositionAttribute")) else {
            return false;
        };
        let func: SetWindowCompositionAttributeFn = std::mem::transmute(proc_addr);
        let mut data = WindowCompositionAttribData {
            attrib: WCA_ACCENT_POLICY,
            pv_data: (policy as *mut AccentPolicy).cast(),
            cb_data: size_of::<AccentPolicy>(),
        };
        func(hwnd, &mut data).as_bool()
    }
}

/// Extends the DWM glass sheet across the full client area so premultiplied alpha
/// pixels blend smoothly over live desktop blur.
pub fn extend_frame_full(hwnd: HWND) {
    let margins = MARGINS {
        cxLeftWidth: -1,
        cxRightWidth: -1,
        cyTopHeight: -1,
        cyBottomHeight: -1,
    };
    unsafe {
        let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
    }
}

/// Enables live Windows 11 Acrylic or BlurBehind backdrop on GlassForge's own
/// Tahoe overlay windows (Dock, Menu Bar, Control Center).
pub fn apply_overlay_acrylic(hwnd: HWND, config: &GlassConfig, alpha_scale: f32, rounded: bool) {
    extend_frame_full(hwnd);

    let corner: DWM_WINDOW_CORNER_PREFERENCE = if !rounded {
        DWM_WINDOW_CORNER_PREFERENCE(1) // DWMWCP_DONOTROUND
    } else if config.corner_radius <= 10 {
        DWMWCP_ROUNDSMALL
    } else {
        DWMWCP_ROUND
    };

    let pal = config.palette();
    let dark_mode: BOOL = BOOL::from(pal.is_dark);

    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark_mode as *const BOOL).cast(),
            size_of::<BOOL>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&corner as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
        // Hide the default Win11 opaque border stroke so our Direct2D specular glass rim shines cleanly.
        let border_none = DWMWA_COLOR_NONE;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&border_none as *const u32).cast(),
            size_of::<u32>() as u32,
        );
    }

    let state = if config.blur_sigma <= 10 {
        ACCENT_ENABLE_BLURBEHIND
    } else {
        ACCENT_ENABLE_ACRYLICBLURBEHIND
    };

    let mut policy = AccentPolicy {
        accent_state: state,
        accent_flags: 2,
        gradient_color: config.overlay_acrylic_abgr(alpha_scale),
        animation_id: 0,
    };
    set_window_composition_attribute(hwnd, &mut policy);
}

/// Disables acrylic composition on an overlay window.
pub fn clear_overlay_acrylic(hwnd: HWND) {
    let mut policy = AccentPolicy {
        accent_state: ACCENT_DISABLED,
        accent_flags: 0,
        gradient_color: 0,
        animation_id: 0,
    };
    set_window_composition_attribute(hwnd, &mut policy);
}

/// Applies macOS Tahoe Liquid Glass DWM styling (rounded corners, Acrylic/Mica system backdrop,
/// specular rim border color, immersive dark/light mode, and subtle caption tint) to a desktop window.
pub fn apply_window_liquid_glass(hwnd: HWND, config: &GlassConfig) -> bool {
    let pal = config.palette();
    let corner: DWM_WINDOW_CORNER_PREFERENCE = if config.corner_radius <= 8 {
        DWMWCP_ROUNDSMALL
    } else {
        DWMWCP_ROUND
    };

    // Map blur sigma & opacity cleanly to Windows 11 DWM backdrop tiers:
    // High blur / translucent => DWMSBT_TRANSIENTWINDOW (3 = Acrylic)
    // Lower blur => DWMSBT_MAINWINDOW (2 = Mica) or DWMSBT_TABBEDWINDOW (4 = Mica Alt)
    let backdrop_type: DWM_SYSTEMBACKDROP_TYPE = if config.blur_sigma >= 18 {
        DWM_SYSTEMBACKDROP_TYPE(3) // Acrylic
    } else if config.blur_sigma >= 10 {
        DWM_SYSTEMBACKDROP_TYPE(4) // Tabbed Mica Alt
    } else {
        DWM_SYSTEMBACKDROP_TYPE(2) // Mica
    };

    let dark_mode = BOOL::from(pal.is_dark);
    let border_color = pal.dwm_border_bgr;
    let caption_color = blend_caption_tint(pal.dwm_caption_bgr, pal.is_dark, config.opacity_percent);

    unsafe {
        let mut applied_any = false;
        if DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&corner as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        )
        .is_ok()
        {
            applied_any = true;
        }

        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark_mode as *const BOOL).cast(),
            size_of::<BOOL>() as u32,
        );

        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&border_color as *const u32).cast(),
            size_of::<u32>() as u32,
        );

        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            (&caption_color as *const u32).cast(),
            size_of::<u32>() as u32,
        );

        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&backdrop_type as *const DWM_SYSTEMBACKDROP_TYPE).cast(),
            size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
        );

        applied_any
    }
}

/// Restores a desktop window back to default Windows 11 DWM chrome.
pub fn restore_window_dwm_defaults(hwnd: HWND) {
    let default_corner = DWMWCP_DEFAULT;
    let default_backdrop = DWM_SYSTEMBACKDROP_TYPE(0); // DWMSBT_AUTO
    let default_color = DWMWA_COLOR_DEFAULT;
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&default_corner as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&default_color as *const u32).cast(),
            size_of::<u32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            (&default_color as *const u32).cast(),
            size_of::<u32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&default_backdrop as *const DWM_SYSTEMBACKDROP_TYPE).cast(),
            size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
        );
    }
}

/// Checks if a window is cloaked by the Windows shell (virtual desktops, background UWP frames).
pub fn is_window_cloaked(hwnd: HWND) -> bool {
    let mut cloaked: u32 = 0;
    unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&mut cloaked as *mut u32).cast(),
            size_of::<u32>() as u32,
        )
        .is_ok()
            && cloaked != 0
    }
}

fn blend_caption_tint(base_bgr: u32, is_dark: bool, opacity_percent: u32) -> u32 {
    let r = (base_bgr & 0xFF) as f32;
    let g = ((base_bgr >> 8) & 0xFF) as f32;
    let b = ((base_bgr >> 16) & 0xFF) as f32;
    let t = ((opacity_percent as f32 - 20.0) / 65.0).clamp(0.0, 1.0);
    let target = if is_dark { 10.0 } else { 255.0 };
    let mix = 1.0 - (t * 0.25);
    let nr = (r * mix + target * (1.0 - mix)).clamp(0.0, 255.0) as u32;
    let ng = (g * mix + target * (1.0 - mix)).clamp(0.0, 255.0) as u32;
    let nb = (b * mix + target * (1.0 - mix)).clamp(0.0, 255.0) as u32;
    (nb << 16) | (ng << 8) | nr
}
