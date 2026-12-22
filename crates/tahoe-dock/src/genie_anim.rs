use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use glassforge_common::taskbar::{get_primary_monitor_info, get_visible_window_rect};
use glassforge_common::{
    GlassConfig, DOCK_POS_LEFT, DOCK_POS_RIGHT, EASING_QUARTIC, EASING_SNAPPY,
    MIN_EFFECT_MAGIC_LAMP,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    BOOL, COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_TRANSITIONS_FORCEDISABLED};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject,
    SetStretchBltMode, StretchBlt, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    BLENDFUNCTION, DIB_RGB_COLORS, HALFTONE, SRCCOPY,
};
use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowPlacement, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindow, RegisterClassW, SetForegroundWindow, ShowWindow,
    UpdateLayeredWindow, CS_HREDRAW, CS_VREDRAW, SW_MINIMIZE, SW_RESTORE, SW_SHOWNOACTIVATE,
    ULW_ALPHA, WINDOWPLACEMENT, WNDCLASSW, WPF_RESTORETOMAXIMIZED, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const GENIE_CLASS: PCWSTR = w!("GlassForgeGenieAnimWnd");
static GENIE_CLASS_REG: OnceLock<()> = OnceLock::new();

#[derive(Clone)]
pub struct CapturedWindow {
    pub width: i32,
    pub height: i32,
    /// Top-down 32bpp BGRA pixels with alpha = 255 for opaque window interior
    pub bgra: Vec<u8>,
    pub screen_rect: RECT,
}

#[derive(Default)]
struct GenieCache {
    /// Last known bitmap & screen rect for minimized windows (used for reverse Magic Lamp restore!)
    snapshots: HashMap<isize, CapturedWindow>,
    /// Last known on-screen visible rect per HWND (fallback when EVENT_SYSTEM_MINIMIZESTART fires)
    last_rects: HashMap<isize, RECT>,
    /// HWNDs currently playing a Magic Lamp / Scale animation (prevents duplicate triggers)
    animating: HashSet<isize>,
    /// HWNDs whose minimize/restore was explicitly started by GlassForge Dock click
    self_triggered: HashSet<isize>,
}

static CACHE: OnceLock<Mutex<GenieCache>> = OnceLock::new();

fn cache() -> &'static Mutex<GenieCache> {
    CACHE.get_or_init(|| Mutex::new(GenieCache::default()))
}

/// Records the latest visible on-screen rectangle of an active window so global
/// `EVENT_SYSTEM_MINIMIZESTART` hooks always know the exact pre-minimize geometry.
pub fn record_window_rect(hwnd: HWND) {
    if hwnd.is_invalid() {
        return;
    }
    unsafe {
        if IsIconic(hwnd).as_bool() {
            return;
        }
    }
    if let Some(rc) = get_visible_window_rect(hwnd) {
        if (rc.right - rc.left) >= 120 && (rc.bottom - rc.top) >= 80 {
            if let Ok(mut g) = cache().lock() {
                if g.last_rects.len() > 64 {
                    g.last_rects.clear();
                }
                g.last_rects.insert(hwnd.0 as isize, rc);
            }
        }
    }
}

pub fn is_self_triggered(hwnd: HWND) -> bool {
    cache()
        .lock()
        .map(|g| g.self_triggered.contains(&(hwnd.0 as isize)))
        .unwrap_or(false)
}

fn set_dwm_transitions_disabled(hwnd: HWND, disabled: bool) {
    let val = BOOL::from(disabled);
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_TRANSITIONS_FORCEDISABLED,
            (&val as *const BOOL).cast(),
            size_of::<BOOL>() as u32,
        );
    }
}

/// Captures a fast downscaled (<= 560x420) top-down BGRA snapshot of `hwnd`.
/// Uses `PrintWindow(..., PW_RENDERFULLCONTENT)` first (works with Chromium/Edge/DWM),
/// falling back to screen DC `BitBlt` if needed.
pub fn capture_window_bitmap(hwnd: HWND, fallback_rect: Option<RECT>) -> Option<CapturedWindow> {
    let screen_rect = get_visible_window_rect(hwnd)
        .filter(|r| (r.right - r.left) >= 80 && (r.bottom - r.top) >= 60)
        .or(fallback_rect)?;

    let full_w = (screen_rect.right - screen_rect.left).max(1);
    let full_h = (screen_rect.bottom - screen_rect.top).max(1);

    // High-clarity capture (up to 960x600) while keeping per-frame Genie warp < 2.5ms at 60 FPS
    let max_w = 960.0f32;
    let max_h = 600.0f32;
    let scale = (max_w / full_w as f32)
        .min(max_h / full_h as f32)
        .min(1.0);
    let dst_w = ((full_w as f32 * scale).round() as i32).clamp(48, 960);
    let dst_h = ((full_h as f32 * scale).round() as i32).clamp(48, 600);

    unsafe {
        let screen_dc = GetDC(HWND::default());
        if screen_dc.is_invalid() {
            return None;
        }

        // Step 1: Full-size temporary DIB for PrintWindow / desktop capture
        let mut raw_w = full_w;
        let mut raw_h = full_h;
        let mut win_rc = RECT::default();
        if GetWindowRect(hwnd, &mut win_rc).is_ok() {
            raw_w = (win_rc.right - win_rc.left).max(full_w);
            raw_h = (win_rc.bottom - win_rc.top).max(full_h);
        }

        let src_dc = CreateCompatibleDC(screen_dc);
        let dst_dc = CreateCompatibleDC(screen_dc);
        if src_dc.is_invalid() || dst_dc.is_invalid() {
            if !src_dc.is_invalid() {
                let _ = DeleteDC(src_dc);
            }
            if !dst_dc.is_invalid() {
                let _ = DeleteDC(dst_dc);
            }
            let _ = ReleaseDC(HWND::default(), screen_dc);
            return None;
        }

        let src_bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: raw_w,
                biHeight: -raw_h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut src_bits: *mut c_void = ptr::null_mut();
        let Ok(src_dib) =
            CreateDIBSection(src_dc, &src_bmi, DIB_RGB_COLORS, &mut src_bits, None, 0)
        else {
            let _ = DeleteDC(src_dc);
            let _ = DeleteDC(dst_dc);
            let _ = ReleaseDC(HWND::default(), screen_dc);
            return None;
        };
        let old_src = SelectObject(src_dc, src_dib);

        let dst_bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: dst_w,
                biHeight: -dst_h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut dst_bits: *mut c_void = ptr::null_mut();
        let Ok(dst_dib) =
            CreateDIBSection(dst_dc, &dst_bmi, DIB_RGB_COLORS, &mut dst_bits, None, 0)
        else {
            let _ = SelectObject(src_dc, old_src);
            let _ = DeleteObject(src_dib);
            let _ = DeleteDC(src_dc);
            let _ = DeleteDC(dst_dc);
            let _ = ReleaseDC(HWND::default(), screen_dc);
            return None;
        };
        let old_dst = SelectObject(dst_dc, dst_dib);

        // For same-process windows (e.g. GlassForge Studio), avoid cross-thread synchronous
        // PrintWindow (WM_PRINT) and read directly from the live desktop screen DC cleanly.
        let mut win_pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut win_pid));
        let same_proc = win_pid == GetCurrentProcessId();

        // PW_RENDERFULLCONTENT = 2
        let pw_ok = !same_proc && PrintWindow(hwnd, src_dc, PRINT_WINDOW_FLAGS(2)).as_bool();
        let mut captured_ok = false;

        if pw_ok && !src_bits.is_null() {
            // Sample a few pixels to verify PrintWindow didn't return an all-black frame
            let slice =
                std::slice::from_raw_parts(src_bits.cast::<u8>(), (raw_w * raw_h * 4) as usize);
            let stride = ((raw_w * raw_h) as usize / 64).max(1);
            let has_content = (0..(raw_w * raw_h) as usize)
                .step_by(stride)
                .any(|i| slice[i * 4] != 0 || slice[i * 4 + 1] != 0 || slice[i * 4 + 2] != 0);
            if has_content {
                let off_x = (screen_rect.left - win_rc.left).max(0);
                let off_y = (screen_rect.top - win_rc.top).max(0);
                let crop_w = full_w.min(raw_w - off_x).max(1);
                let crop_h = full_h.min(raw_h - off_y).max(1);
                let _ = SetStretchBltMode(dst_dc, HALFTONE);
                let _ = StretchBlt(
                    dst_dc, 0, 0, dst_w, dst_h, src_dc, off_x, off_y, crop_w, crop_h, SRCCOPY,
                );
                captured_ok = true;
            }
        }

        if !captured_ok {
            // Fallback: copy visible window area straight from the live screen DC
            let _ = SetStretchBltMode(dst_dc, HALFTONE);
            let _ = StretchBlt(
                dst_dc,
                0,
                0,
                dst_w,
                dst_h,
                screen_dc,
                screen_rect.left,
                screen_rect.top,
                full_w,
                full_h,
                SRCCOPY,
            );
        }

        let byte_len = (dst_w * dst_h * 4) as usize;
        let mut bgra = vec![0u8; byte_len];
        if !dst_bits.is_null() {
            ptr::copy_nonoverlapping(dst_bits.cast::<u8>(), bgra.as_mut_ptr(), byte_len);
        }

        let _ = SelectObject(src_dc, old_src);
        let _ = DeleteObject(src_dib);
        let _ = DeleteDC(src_dc);
        let _ = SelectObject(dst_dc, old_dst);
        let _ = DeleteObject(dst_dib);
        let _ = DeleteDC(dst_dc);
        let _ = ReleaseDC(HWND::default(), screen_dc);

        // Ensure opaque alpha on all window pixels (GDI BitBlt leaves alpha byte 0)
        for px in bgra.chunks_exact_mut(4) {
            px[3] = 255;
        }

        Some(CapturedWindow {
            width: dst_w,
            height: dst_h,
            bgra,
            screen_rect,
        })
    }
}

/// Generates a clean Tahoe Liquid Glass card snapshot if a previously minimized window has
/// no cached pre-minimize bitmap (e.g. minimized before GlassForge launched).
fn synthesize_glass_placeholder(rect: RECT, cfg: &GlassConfig) -> CapturedWindow {
    let full_w = (rect.right - rect.left).max(240);
    let full_h = (rect.bottom - rect.top).max(180);
    let w = 320i32;
    let h = ((320.0 * full_h as f32 / full_w as f32).round() as i32).clamp(160, 320);
    let (r, g, b) = cfg.effective_rgb();
    let (ar, ag, ab) = cfg.accent_rgb();
    let mut bgra = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let is_bar = y < 26;
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            let border = x < 2 || x >= w - 2 || y < 2 || y >= h - 2;
            if border {
                bgra[idx] = ab;
                bgra[idx + 1] = ag;
                bgra[idx + 2] = ar;
                bgra[idx + 3] = 255;
            } else if is_bar {
                bgra[idx] = b.saturating_sub(14);
                bgra[idx + 1] = g.saturating_sub(14);
                bgra[idx + 2] = r.saturating_sub(14);
                bgra[idx + 3] = 255;
            } else {
                bgra[idx] = b;
                bgra[idx + 1] = g;
                bgra[idx + 2] = r;
                bgra[idx + 3] = 255;
            }
        }
    }
    CapturedWindow {
        width: w,
        height: h,
        bgra,
        screen_rect: rect,
    }
}

/// Computes the target screen rectangle for restoring a minimized window.
fn get_restore_target_rect(hwnd: HWND) -> RECT {
    let mon = get_primary_monitor_info();
    unsafe {
        let mut wp = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        if GetWindowPlacement(hwnd, &mut wp).is_ok() {
            if (wp.flags.0 & WPF_RESTORETOMAXIMIZED.0) != 0 {
                return mon.work_rect;
            }
            let r = wp.rcNormalPosition;
            if (r.right - r.left) >= 120 && (r.bottom - r.top) >= 80 {
                return r;
            }
        }
    }
    mon.work_rect
}

/// Animates minimizing a real desktop window into `(dock_x, dock_y)` using either the
/// two-phase cubic-bezier **Magic Lamp (Genie)** funnel or **Scale** effect, then minimizes
/// the real Win32 window without conflicting native DWM animation.
pub fn animate_minimize_window(
    hwnd: HWND,
    dock_x: i32,
    dock_y: i32,
    cfg: GlassConfig,
    issue_show_minimize: bool,
) {
    let raw = hwnd.0 as isize;
    if raw == 0 || !unsafe { IsWindow(hwnd).as_bool() } {
        return;
    }

    let fallback_rc = {
        let Ok(mut g) = cache().lock() else {
            return;
        };
        if g.animating.contains(&raw) {
            return;
        }
        g.animating.insert(raw);
        if issue_show_minimize {
            g.self_triggered.insert(raw);
        }
        g.last_rects.get(&raw).copied()
    };

    let captured = capture_window_bitmap(hwnd, fallback_rc);

    if let Some(cap) = &captured {
        if let Ok(mut g) = cache().lock() {
            if g.snapshots.len() >= 12 {
                g.snapshots.clear();
            }
            g.snapshots.insert(raw, cap.clone());
        }
    }

    if issue_show_minimize {
        set_dwm_transitions_disabled(hwnd, true);
        unsafe {
            let _ = ShowWindow(hwnd, SW_MINIMIZE);
        }
        set_dwm_transitions_disabled(hwnd, false);
    }

    let Some(cap) = captured else {
        if let Ok(mut g) = cache().lock() {
            g.animating.remove(&raw);
            g.self_triggered.remove(&raw);
        }
        return;
    };

    let cap_arc = Arc::new(cap);
    let _ = thread::Builder::new()
        .name("glassforge-genie-min".into())
        .spawn(move || {
            run_overlay_animation(&cap_arc, dock_x, dock_y, cfg, true);
            if let Ok(mut g) = cache().lock() {
                g.animating.remove(&raw);
                g.self_triggered.remove(&raw);
            }
        });
}

/// Animates restoring a minimized real desktop window OUT of `(dock_x, dock_y)` using the
/// reverse **Magic Lamp (Genie)** or **Scale** effect, then restores & focuses the real window.
pub fn animate_restore_window(hwnd: HWND, dock_x: i32, dock_y: i32, cfg: GlassConfig) {
    let raw = hwnd.0 as isize;
    if raw == 0 || !unsafe { IsWindow(hwnd).as_bool() } {
        return;
    }

    let target_rect = get_restore_target_rect(hwnd);
    let snapshot = {
        let Ok(mut g) = cache().lock() else {
            return;
        };
        if g.animating.contains(&raw) {
            return;
        }
        g.animating.insert(raw);
        g.self_triggered.insert(raw);
        let mut snap = g
            .snapshots
            .get(&raw)
            .cloned()
            .unwrap_or_else(|| synthesize_glass_placeholder(target_rect, &cfg));
        snap.screen_rect = target_rect;
        snap
    };

    let snap_arc = Arc::new(snapshot);
    let _ = thread::Builder::new()
        .name("glassforge-genie-res".into())
        .spawn(move || {
            run_overlay_animation(&snap_arc, dock_x, dock_y, cfg, false);
            let h = HWND(raw as *mut _);
            if unsafe { IsWindow(h).as_bool() } {
                set_dwm_transitions_disabled(h, true);
                unsafe {
                    let _ = ShowWindow(h, SW_RESTORE);
                    let _ = SetForegroundWindow(h);
                }
                set_dwm_transitions_disabled(h, false);
            }
            if let Ok(mut g) = cache().lock() {
                g.animating.remove(&raw);
                g.self_triggered.remove(&raw);
            }
        });
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
fn apply_easing(p: f32, easing_id: u32) -> f32 {
    let p = p.clamp(0.0, 1.0);
    match easing_id {
        EASING_QUARTIC => {
            if p < 0.5 {
                8.0 * p * p * p * p
            } else {
                1.0 - (-2.0 * p + 2.0).powi(4) / 2.0
            }
        }
        EASING_SNAPPY => 1.0 - (1.0 - p).powi(3),
        _ => p * p * (3.0 - 2.0 * p),
    }
}

unsafe extern "system" fn genie_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

/// Runs the 60fps per-pixel alpha `UpdateLayeredWindow` Genie / Scale warp animation.
fn run_overlay_animation(
    cap: &CapturedWindow,
    dock_x: i32,
    dock_y: i32,
    cfg: GlassConfig,
    minimizing: bool,
) {
    let mon = get_primary_monitor_info();
    let dpi = mon.dpi_scale.clamp(1.0, 2.5);
    let pad = (42.0 * dpi).round() as i32;

    let ov_left = cap
        .screen_rect
        .left
        .min(dock_x - pad)
        .max(mon.full_rect.left);
    let ov_top = cap.screen_rect.top.min(dock_y - pad).max(mon.full_rect.top);
    let ov_right = cap
        .screen_rect
        .right
        .max(dock_x + pad)
        .min(mon.full_rect.right);
    let ov_bottom = cap
        .screen_rect
        .bottom
        .max(dock_y + pad)
        .min(mon.full_rect.bottom);

    let ov_w = (ov_right - ov_left).max(16);
    let ov_h = (ov_bottom - ov_top).max(16);

    unsafe {
        let Ok(hmod) = GetModuleHandleW(None) else {
            return;
        };
        let hinst: HINSTANCE = hmod.into();

        GENIE_CLASS_REG.get_or_init(|| {
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(genie_wnd_proc),
                hInstance: hinst,
                lpszClassName: GENIE_CLASS,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);
        });

        let Ok(hwnd) = CreateWindowExW(
            WS_EX_LAYERED
                | WS_EX_TRANSPARENT
                | WS_EX_TOPMOST
                | WS_EX_TOOLWINDOW
                | WS_EX_NOACTIVATE,
            GENIE_CLASS,
            w!("GlassForge Magic Lamp"),
            WS_POPUP,
            ov_left,
            ov_top,
            ov_w,
            ov_h,
            None,
            None,
            hinst,
            None,
        ) else {
            return;
        };

        let screen_dc = GetDC(HWND::default());
        let mem_dc = CreateCompatibleDC(screen_dc);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: ov_w,
                biHeight: -ov_h, // top-down 32bpp premultiplied BGRA
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = ptr::null_mut();
        let Ok(dib) = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            let _ = DeleteDC(mem_dc);
            let _ = ReleaseDC(HWND::default(), screen_dc);
            let _ = DestroyWindow(hwnd);
            return;
        };
        let old = SelectObject(mem_dc, dib);

        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);

        let rl = (cap.screen_rect.left - ov_left) as f32;
        let rt = (cap.screen_rect.top - ov_top) as f32;
        let rr = (cap.screen_rect.right - ov_left) as f32;
        let rb = (cap.screen_rect.bottom - ov_top) as f32;
        let dx = (dock_x - ov_left) as f32;
        let dy = (dock_y - ov_top) as f32;

        let base_dur_ms = cfg.minimize_duration_ms.clamp(240, 800) as f32;
        let duration_ms = if cfg.minimize_effect == MIN_EFFECT_MAGIC_LAMP {
            base_dur_ms
        } else {
            (base_dur_ms * 0.68).max(180.0)
        };
        let neck_half = (18.0 * dpi).max(14.0);
        let buf_len = (ov_w * ov_h * 4) as usize;
        let frame_buf = std::slice::from_raw_parts_mut(bits.cast::<u8>(), buf_len);

        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let dst_pt = POINT {
            x: ov_left,
            y: ov_top,
        };
        let src_pt = POINT { x: 0, y: 0 };
        let wnd_sz = SIZE { cx: ov_w, cy: ov_h };

        let start = Instant::now();
        let frame_budget = Duration::from_millis(16);

        loop {
            let frame_start = Instant::now();
            let elapsed_ms = start.elapsed().as_secs_f32() * 1000.0;
            let raw = (elapsed_ms / duration_ms).clamp(0.0, 1.0);
            let p = if minimizing { raw } else { 1.0 - raw };
            let ease = apply_easing(p, cfg.minimize_easing);

            // Clear canvas
            ptr::write_bytes(frame_buf.as_mut_ptr(), 0, buf_len);

            if cfg.minimize_effect == MIN_EFFECT_MAGIC_LAMP {
                match cfg.dock_position {
                    DOCK_POS_LEFT | DOCK_POS_RIGHT => {
                        render_genie_horizontal(
                            frame_buf,
                            ov_w,
                            ov_h,
                            cap,
                            rl,
                            rt,
                            rr,
                            rb,
                            dx,
                            dy,
                            neck_half,
                            ease,
                            cfg.dock_position == DOCK_POS_LEFT,
                        );
                    }
                    _ => {
                        render_genie_vertical(
                            frame_buf, ov_w, ov_h, cap, rl, rt, rr, rb, dx, dy, neck_half, ease,
                        );
                    }
                }
            } else {
                render_scale_frame(frame_buf, ov_w, ov_h, cap, rl, rt, rr, rb, dx, dy, ease);
            }

            let _ = UpdateLayeredWindow(
                hwnd,
                screen_dc,
                Some(&dst_pt),
                Some(&wnd_sz),
                mem_dc,
                Some(&src_pt),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );

            if raw >= 1.0 {
                break;
            }
            let spent = frame_start.elapsed();
            if spent < frame_budget {
                thread::sleep(frame_budget - spent);
            }
        }

        let _ = SelectObject(mem_dc, old);
        let _ = DeleteObject(dib);
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(HWND::default(), screen_dc);
        let _ = DestroyWindow(hwnd);
    }
}

/// True two-phase cubic-bezier Magic Lamp (Genie) funnel warp into a Bottom Dock icon.
#[allow(clippy::too_many_arguments)]
fn render_genie_vertical(
    dst: &mut [u8],
    ov_w: i32,
    ov_h: i32,
    src: &CapturedWindow,
    rl: f32,
    rt: f32,
    rr: f32,
    rb: f32,
    dx: f32,
    dy: f32,
    neck_half: f32,
    ease: f32,
) {
    // Phase 1 (0..34%): rapidly pinch bottom into curved Magic Lamp funnel pointing straight into Dock icon.
    // Phase 2 (20..100%): smoothly pour the window down through the curved funnel neck.
    let pinch_lin = (ease / 0.34).clamp(0.0, 1.0);
    let pinch = 1.0 - (1.0 - pinch_lin) * (1.0 - pinch_lin);
    let slide_raw = ((ease - 0.20) / 0.80).clamp(0.0, 1.0);
    let slide = slide_raw * slide_raw * (3.0 - 2.0 * slide_raw);

    let cur_bot = lerp(rb, dy, (ease * 1.65).clamp(0.0, 1.0));
    let cur_top = lerp(rt, (dy - neck_half * 0.65).max(rt), slide);
    let cur_h = cur_bot - cur_top;
    if cur_h < 1.5 {
        return;
    }

    let funnel_span = (dy - rt).max(1.0);
    let frame_alpha = (1.0 - 0.68 * slide * slide).clamp(0.10, 1.0);

    let y_min = (cur_top.floor() as i32).max(0);
    let y_max = (cur_bot.ceil() as i32).min(ov_h - 1);
    let src_w = src.width;
    let src_h = src.height;
    let src_data = &src.bgra;

    for y in y_min..=y_max {
        let yf = y as f32;
        let v = ((yf - cur_top) / cur_h).clamp(0.0, 0.9999);
        let sy = (v * src_h as f32) as i32;
        let src_row_off = (sy * src_w * 4) as usize;

        // Screen-space cubic smoothstep Genie funnel S-curve!
        let s_norm = ((yf - rt) / funnel_span).clamp(0.0, 1.0);
        let s_curve = s_norm * s_norm * (3.0 - 2.0 * s_norm);
        let pinch_t = pinch * (0.06 + 0.94 * s_curve);

        let f_left = lerp(rl, dx - neck_half, pinch_t);
        let f_right = lerp(rr, dx + neck_half, pinch_t);

        let row_left = lerp(f_left, dx - neck_half, slide * 0.45);
        let row_right = lerp(f_right, dx + neck_half, slide * 0.45);
        let row_w = row_right - row_left;
        if row_w < 1.0 {
            continue;
        }

        let x_min = (row_left.floor() as i32).max(0);
        let x_max = (row_right.ceil() as i32).min(ov_w - 1);
        if x_min > x_max {
            continue;
        }

        let inv_row_w = (src_w as f32) / row_w;
        let dst_row_off = (y * ov_w * 4) as usize;

        for x in x_min..=x_max {
            let xf = x as f32;
            // Smooth 1px anti-aliasing along the curved left & right funnel silhouette
            let edge_cov = (xf - row_left + 0.5)
                .clamp(0.0, 1.0)
                .min((row_right - xf + 0.5).clamp(0.0, 1.0));
            let alpha_u = ((frame_alpha * edge_cov * 255.0).round() as u32).min(255);
            if alpha_u == 0 {
                continue;
            }
            // Sub-pixel linear horizontal sampling eliminates text/line shimmer during Genie warp
            let sxf = ((xf - row_left) * inv_row_w).clamp(0.0, (src_w - 1) as f32);
            let sx0 = sxf as i32;
            let sx1 = (sx0 + 1).min(src_w - 1);
            let fx = ((sxf - sx0 as f32) * 256.0) as u32;
            let inv_fx = 256 - fx;
            let i0 = src_row_off + (sx0 as usize) * 4;
            let i1 = src_row_off + (sx1 as usize) * 4;

            let sb = (src_data[i0] as u32 * inv_fx + src_data[i1] as u32 * fx) >> 8;
            let sg = (src_data[i0 + 1] as u32 * inv_fx + src_data[i1 + 1] as u32 * fx) >> 8;
            let sr = (src_data[i0 + 2] as u32 * inv_fx + src_data[i1 + 2] as u32 * fx) >> 8;

            // Delicate Tahoe Liquid Glass specular edge gleam along curved funnel walls
            let rim_boost = if (xf - row_left) < 1.8 || (row_right - xf) < 1.8 {
                26u32
            } else {
                0u32
            };
            let d_idx = dst_row_off + (x as usize) * 4;
            dst[d_idx] = (((sb + rim_boost).min(255) * alpha_u) / 255) as u8;
            dst[d_idx + 1] = (((sg + rim_boost).min(255) * alpha_u) / 255) as u8;
            dst[d_idx + 2] = (((sr + rim_boost).min(255) * alpha_u) / 255) as u8;
            dst[d_idx + 3] = alpha_u as u8;
        }
    }
}

/// True two-phase cubic-bezier Magic Lamp (Genie) funnel warp into a Left or Right Dock icon.
#[allow(clippy::too_many_arguments)]
fn render_genie_horizontal(
    dst: &mut [u8],
    ov_w: i32,
    ov_h: i32,
    src: &CapturedWindow,
    rl: f32,
    rt: f32,
    rr: f32,
    rb: f32,
    dx: f32,
    dy: f32,
    neck_half: f32,
    ease: f32,
    is_left_dock: bool,
) {
    let pinch_lin = (ease / 0.34).clamp(0.0, 1.0);
    let pinch = 1.0 - (1.0 - pinch_lin) * (1.0 - pinch_lin);
    let slide_raw = ((ease - 0.20) / 0.80).clamp(0.0, 1.0);
    let slide = slide_raw * slide_raw * (3.0 - 2.0 * slide_raw);

    let (cur_left, cur_right) = if is_left_dock {
        let cl = lerp(rl, dx, (ease * 1.65).clamp(0.0, 1.0));
        let cr = lerp(rr, (dx + neck_half * 0.65).min(rr), slide);
        (cl, cr)
    } else {
        let cr = lerp(rr, dx, (ease * 1.65).clamp(0.0, 1.0));
        let cl = lerp(rl, (dx - neck_half * 0.65).max(rl), slide);
        (cl, cr)
    };
    let cur_w = cur_right - cur_left;
    if cur_w < 1.5 {
        return;
    }

    let funnel_span = if is_left_dock {
        (rr - dx).max(1.0)
    } else {
        (dx - rl).max(1.0)
    };
    let frame_alpha = (1.0 - 0.72 * slide * slide).clamp(0.08, 1.0);

    let x_min = (cur_left.floor() as i32).max(0);
    let x_max = (cur_right.ceil() as i32).min(ov_w - 1);
    let src_w = src.width;
    let src_h = src.height;
    let src_data = &src.bgra;

    for x in x_min..=x_max {
        let xf = x as f32;
        let u = ((xf - cur_left) / cur_w).clamp(0.0, 0.9999);
        let sx = (u * src_w as f32) as i32;

        let s_norm = if is_left_dock {
            ((rr - xf) / funnel_span).clamp(0.0, 1.0)
        } else {
            ((xf - rl) / funnel_span).clamp(0.0, 1.0)
        };
        let s_curve = s_norm * s_norm * (3.0 - 2.0 * s_norm);
        let pinch_t = pinch * (0.08 + 0.92 * s_curve);

        let f_top = lerp(rt, dy - neck_half, pinch_t);
        let f_bot = lerp(rb, dy + neck_half, pinch_t);
        let col_top = lerp(f_top, dy - neck_half, slide * 0.42);
        let col_bot = lerp(f_bot, dy + neck_half, slide * 0.42);
        let col_h = col_bot - col_top;
        if col_h < 1.0 {
            continue;
        }

        let y_min = (col_top.floor() as i32).max(0);
        let y_max = (col_bot.ceil() as i32).min(ov_h - 1);
        let inv_col_h = (src_h as f32) / col_h;

        for y in y_min..=y_max {
            let yf = y as f32;
            let edge_cov = (yf - col_top + 0.5)
                .clamp(0.0, 1.0)
                .min((col_bot - yf + 0.5).clamp(0.0, 1.0));
            let alpha_u = ((frame_alpha * edge_cov * 255.0).round() as u32).min(255);
            if alpha_u == 0 {
                continue;
            }
            let syf = ((yf - col_top) * inv_col_h).clamp(0.0, (src_h - 1) as f32);
            let sy0 = syf as i32;
            let sy1 = (sy0 + 1).min(src_h - 1);
            let fy = ((syf - sy0 as f32) * 256.0) as u32;
            let inv_fy = 256 - fy;
            let i0 = ((sy0 * src_w + sx) * 4) as usize;
            let i1 = ((sy1 * src_w + sx) * 4) as usize;
            let sb = (src_data[i0] as u32 * inv_fy + src_data[i1] as u32 * fy) >> 8;
            let sg = (src_data[i0 + 1] as u32 * inv_fy + src_data[i1 + 1] as u32 * fy) >> 8;
            let sr = (src_data[i0 + 2] as u32 * inv_fy + src_data[i1 + 2] as u32 * fy) >> 8;
            let rim = if (yf - col_top) < 1.8 || (col_bot - yf) < 1.8 { 24u32 } else { 0u32 };
            let d_idx = ((y * ov_w + x) * 4) as usize;

            dst[d_idx] = (((sb + rim).min(255) * alpha_u) / 255) as u8;
            dst[d_idx + 1] = (((sg + rim).min(255) * alpha_u) / 255) as u8;
            dst[d_idx + 2] = (((sr + rim).min(255) * alpha_u) / 255) as u8;
            dst[d_idx + 3] = alpha_u as u8;
        }
    }
}

/// Crisp Scale minimize/restore animation directly into `(dx, dy)`.
#[allow(clippy::too_many_arguments)]
fn render_scale_frame(
    dst: &mut [u8],
    ov_w: i32,
    ov_h: i32,
    src: &CapturedWindow,
    rl: f32,
    rt: f32,
    rr: f32,
    rb: f32,
    dx: f32,
    dy: f32,
    ease: f32,
) {
    let half = 14.0;
    let cur_l = lerp(rl, dx - half, ease);
    let cur_t = lerp(rt, dy - half, ease);
    let cur_r = lerp(rr, dx + half, ease);
    let cur_b = lerp(rb, dy + half, ease);
    let cur_w = cur_r - cur_l;
    let cur_h = cur_b - cur_t;
    if cur_w < 1.5 || cur_h < 1.5 {
        return;
    }

    let alpha_u = (((1.0 - ease * 0.90).clamp(0.05, 1.0) * 255.0).round() as u32).min(255);
    let y_min = (cur_t.floor() as i32).max(0);
    let y_max = (cur_b.ceil() as i32).min(ov_h - 1);
    let x_min = (cur_l.floor() as i32).max(0);
    let x_max = (cur_r.ceil() as i32).min(ov_w - 1);
    let src_w = src.width;
    let src_h = src.height;
    let src_data = &src.bgra;
    let inv_w = (src_w as f32) / cur_w;
    let inv_h = (src_h as f32) / cur_h;

    for y in y_min..=y_max {
        let sy = (((y as f32 - cur_t) * inv_h) as i32).clamp(0, src_h - 1);
        let src_row_off = (sy * src_w * 4) as usize;
        let dst_row_off = (y * ov_w * 4) as usize;
        for x in x_min..=x_max {
            let sxf = ((x as f32 - cur_l) * inv_w).clamp(0.0, (src_w - 1) as f32);
            let sx0 = sxf as i32;
            let sx1 = (sx0 + 1).min(src_w - 1);
            let fx = ((sxf - sx0 as f32) * 256.0) as u32;
            let inv_fx = 256 - fx;
            let i0 = src_row_off + (sx0 as usize) * 4;
            let i1 = src_row_off + (sx1 as usize) * 4;
            let sb = (src_data[i0] as u32 * inv_fx + src_data[i1] as u32 * fx) >> 8;
            let sg = (src_data[i0 + 1] as u32 * inv_fx + src_data[i1 + 1] as u32 * fx) >> 8;
            let sr = (src_data[i0 + 2] as u32 * inv_fx + src_data[i1 + 2] as u32 * fx) >> 8;
            let d_idx = dst_row_off + (x as usize) * 4;
            dst[d_idx] = ((sb * alpha_u) / 255) as u8;
            dst[d_idx + 1] = ((sg * alpha_u) / 255) as u8;
            dst[d_idx + 2] = ((sr * alpha_u) / 255) as u8;
            dst[d_idx + 3] = alpha_u as u8;
        }
    }
}
