use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Instant;

use glassforge_common::graphics::{capture_blurred_desktop_bgra, GlassCanvas};
use glassforge_common::icons::{draw_magnifying_glass, extract_shell_icon_bgra};
use glassforge_common::system::{
    discover_installed_apps, open_shell_target, user_desktop_dir, user_documents_dir,
    user_downloads_dir, InstalledAppEntry,
};
use glassforge_common::taskbar::get_primary_monitor_info;
use glassforge_common::{
    GlassConfig, HOST_ACTION_CYCLE_ICON_STYLE, HOST_ACTION_OPEN_ABOUT_MAC,
    HOST_ACTION_OPEN_LAUNCHPAD, HOST_ACTION_OPEN_MISSION_CONTROL, HOST_ACTION_OPEN_STUDIO,
    HOST_ACTION_RESTORE_SHELL, HOST_ACTION_SET_PRESET, HOST_ACTION_TOGGLE_DOCK_AUTOHIDE,
    HOST_ACTION_TOGGLE_FOCUS, HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT,
    HOST_ACTION_TOGGLE_STAGE_MANAGER, HOST_ACTION_TOGGLE_THEME, PRESET_CLEAR, PRESET_MIDNIGHT,
    PRESET_TINTED,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VK_BACK, VK_DOWN, VK_ESCAPE, VK_RETURN, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, IsWindowVisible, KillTimer,
    LoadCursorW, RegisterClassW, SetTimer, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE,
    SW_HIDE, SW_SHOW, WA_INACTIVE, WM_ACTIVATE, WM_CHAR, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE,
    WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::dispatch_host_action;

const SPOTLIGHT_CLASS: PCWSTR = w!("GlassForgeSpotlightWnd");
const TIMER_SPOT_ANIM: usize = 501;
static CLASS_REG: OnceLock<()> = OnceLock::new();

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

// ============================================================================
// REAL PURE-RUST MATH CALCULATOR & UNIT CONVERTER (matches video `08:53`!)
// Supports: `12 kg to pounds`, `72 f to c`, `5 km to miles`, `100 usd to eur`,
// `(128 + 64) * 3`, `15% of 240`, etc.
// ============================================================================
#[derive(Clone, Debug)]
struct CalcResult {
    headline: String,
    detail: String,
    inline_hint: String,
}

fn evaluate_math_or_conversion(raw: &str) -> Option<CalcResult> {
    let q = raw.trim();
    if q.len() < 2 {
        return None;
    }
    let low = q.to_ascii_lowercase();

    // 1. Percentage: "X% of Y"
    if let Some((lhs, rhs)) = low.split_once("% of ") {
        if let (Ok(pct), Ok(val)) = (lhs.trim().parse::<f64>(), rhs.trim().parse::<f64>()) {
            let res = (pct / 100.0) * val;
            let fmt = format_num(res);
            return Some(CalcResult {
                headline: fmt.clone(),
                detail: format!("{}% of {}", format_num(pct), format_num(val)),
                inline_hint: format!("= {}", fmt),
            });
        }
    }

    // 2. Unit / Currency conversion: "<num> <unitA> to/in <unitB>"
    let sep = if low.contains(" to ") {
        Some(" to ")
    } else if low.contains(" in ") {
        Some(" in ")
    } else {
        None
    };
    if let Some(sp) = sep {
        if let Some((left, right)) = low.split_once(sp) {
            let left = left.trim();
            let to_unit = right.trim();
            // Split leading number and from_unit (allows both "12 kg" and "12kg")
            let num_end = left
                .char_indices()
                .find(|&(_, c)| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+'))
                .map(|(i, _)| i)
                .unwrap_or(left.len());
            if num_end > 0 && num_end < left.len() {
                if let Ok(val) = left[..num_end].trim().parse::<f64>() {
                    let from_unit = left[num_end..].trim();
                    if let Some((out_val, out_label, in_label)) = convert_units(val, from_unit, to_unit) {
                        let f_out = format_num(out_val);
                        let headline = format!("{} {}", f_out, out_label);
                        return Some(CalcResult {
                            inline_hint: format!("= {}", headline),
                            headline,
                            detail: format!("{} {}", format_num(val), in_label),
                        });
                    }
                }
            }
        }
    }

    // 3. Arithmetic expression (must contain an operator so bare numbers don't trigger)
    if q.chars().any(|c| matches!(c, '+' | '-' | '*' | '/' | '^' | '×' | '÷'))
        && q.chars().all(|c| {
            c.is_ascii_digit()
                || c.is_ascii_whitespace()
                || matches!(c, '.' | '+' | '-' | '*' | '/' | '^' | '(' | ')' | '×' | '÷')
        })
    {
        let normalized = q.replace('×', "*").replace('÷', "/");
        if let Some(val) = eval_expr(&normalized) {
            if val.is_finite() {
                let f_out = format_num(val);
                return Some(CalcResult {
                    headline: f_out.clone(),
                    detail: format!("{} =", q),
                    inline_hint: format!("= {}", f_out),
                });
            }
        }
    }
    None
}

fn format_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 && v.abs() < 1e12 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{:.4}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn convert_units(v: f64, from: &str, to: &str) -> Option<(f64, &'static str, &'static str)> {
    let norm = |u: &str| match u.trim() {
        "kg" | "kgs" | "kilogram" | "kilograms" => "kg",
        "lb" | "lbs" | "pound" | "pounds" => "lb",
        "g" | "gram" | "grams" => "g",
        "oz" | "ounce" | "ounces" => "oz",
        "km" | "kilometer" | "kilometers" | "kilometre" | "kilometres" => "km",
        "mi" | "mile" | "miles" => "mi",
        "m" | "meter" | "meters" | "metre" | "metres" => "m",
        "ft" | "foot" | "feet" => "ft",
        "cm" | "centimeter" | "centimeters" => "cm",
        "in" | "inch" | "inches" => "in",
        "c" | "celsius" | "°c" => "c",
        "f" | "fahrenheit" | "°f" => "f",
        "k" | "kelvin" => "k",
        "l" | "liter" | "liters" | "litre" | "litres" => "l",
        "gal" | "gallon" | "gallons" => "gal",
        "gb" | "gigabyte" | "gigabytes" => "gb",
        "mb" | "megabyte" | "megabytes" => "mb",
        "tb" | "terabyte" | "terabytes" => "tb",
        "usd" | "$" | "dollar" | "dollars" => "usd",
        "eur" | "€" | "euro" | "euros" => "eur",
        "gbp" | "£" | "sterling" => "gbp",
        "pkr" | "rupee" | "rupees" => "pkr",
        _ => "",
    };
    let f = norm(from);
    let t = norm(to);
    if f.is_empty() || t.is_empty() || f == t {
        return None;
    }
    // Temperature
    match (f, t) {
        ("c", "f") => return Some((v * 9.0 / 5.0 + 32.0, "°F", "°C")),
        ("f", "c") => return Some(((v - 32.0) * 5.0 / 9.0, "°C", "°F")),
        ("c", "k") => return Some((v + 273.15, "K", "°C")),
        ("k", "c") => return Some((v - 273.15, "°C", "K")),
        _ => {}
    }
    // Mass (base: kg)
    let mass = |u: &str| match u {
        "kg" => Some((1.0, "kilograms")),
        "g" => Some((0.001, "grams")),
        "lb" => Some((0.45359237, "pounds")),
        "oz" => Some((0.028349523, "ounces")),
        _ => None,
    };
    if let (Some((fm, fl)), Some((tm, tl))) = (mass(f), mass(t)) {
        return Some((v * fm / tm, tl, fl));
    }
    // Length (base: m)
    let len = |u: &str| match u {
        "m" => Some((1.0, "meters")),
        "km" => Some((1000.0, "kilometers")),
        "cm" => Some((0.01, "cm")),
        "mi" => Some((1609.344, "miles")),
        "ft" => Some((0.3048, "feet")),
        "in" => Some((0.0254, "inches")),
        _ => None,
    };
    if let (Some((fm, fl)), Some((tm, tl))) = (len(f), len(t)) {
        return Some((v * fm / tm, tl, fl));
    }
    // Volume (base: L)
    let vol = |u: &str| match u {
        "l" => Some((1.0, "liters")),
        "gal" => Some((3.785411784, "gallons")),
        _ => None,
    };
    if let (Some((fm, fl)), Some((tm, tl))) = (vol(f), vol(t)) {
        return Some((v * fm / tm, tl, fl));
    }
    // Data (base: MB)
    let data = |u: &str| match u {
        "mb" => Some((1.0, "MB")),
        "gb" => Some((1024.0, "GB")),
        "tb" => Some((1048576.0, "TB")),
        _ => None,
    };
    if let (Some((fm, fl)), Some((tm, tl))) = (data(f), data(t)) {
        return Some((v * fm / tm, tl, fl));
    }
    // Reference currency estimates (base: USD)
    let cur = |u: &str| match u {
        "usd" => Some((1.0, "USD")),
        "eur" => Some((1.09, "EUR")),
        "gbp" => Some((1.27, "GBP")),
        "pkr" => Some((0.0036, "PKR")),
        _ => None,
    };
    if let (Some((fm, fl)), Some((tm, tl))) = (cur(f), cur(t)) {
        return Some((v * fm / tm, tl, fl));
    }
    None
}

// Clean recursive-descent arithmetic parser: expr = term (('+'|'-') term)*
fn eval_expr(s: &str) -> Option<f64> {
    let bytes: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut pos = 0usize;
    let val = parse_add(&bytes, &mut pos)?;
    if pos == bytes.len() { Some(val) } else { None }
}

fn parse_add(b: &[u8], pos: &mut usize) -> Option<f64> {
    let mut lhs = parse_mul(b, pos)?;
    while *pos < b.len() {
        match b[*pos] {
            b'+' => { *pos += 1; lhs += parse_mul(b, pos)?; }
            b'-' => { *pos += 1; lhs -= parse_mul(b, pos)?; }
            _ => break,
        }
    }
    Some(lhs)
}

fn parse_mul(b: &[u8], pos: &mut usize) -> Option<f64> {
    let mut lhs = parse_pow(b, pos)?;
    while *pos < b.len() {
        match b[*pos] {
            b'*' => { *pos += 1; lhs *= parse_pow(b, pos)?; }
            b'/' => {
                *pos += 1;
                let rhs = parse_pow(b, pos)?;
                if rhs.abs() < 1e-12 { return None; }
                lhs /= rhs;
            }
            _ => break,
        }
    }
    Some(lhs)
}

fn parse_pow(b: &[u8], pos: &mut usize) -> Option<f64> {
    let base = parse_unary(b, pos)?;
    if *pos < b.len() && b[*pos] == b'^' {
        *pos += 1;
        let exp = parse_pow(b, pos)?;
        Some(base.powf(exp))
    } else {
        Some(base)
    }
}

fn parse_unary(b: &[u8], pos: &mut usize) -> Option<f64> {
    if *pos < b.len() && b[*pos] == b'-' {
        *pos += 1;
        return Some(-parse_unary(b, pos)?);
    }
    if *pos < b.len() && b[*pos] == b'+' {
        *pos += 1;
        return parse_unary(b, pos);
    }
    if *pos < b.len() && b[*pos] == b'(' {
        *pos += 1;
        let v = parse_add(b, pos)?;
        if *pos < b.len() && b[*pos] == b')' {
            *pos += 1;
            return Some(v);
        }
        return None;
    }
    let start = *pos;
    while *pos < b.len() && (b[*pos].is_ascii_digit() || b[*pos] == b'.') {
        *pos += 1;
    }
    if *pos == start {
        return None;
    }
    std::str::from_utf8(&b[start..*pos]).ok()?.parse::<f64>().ok()
}

// ============================================================================
// SPOTLIGHT SEARCH RESULTS
// ============================================================================
#[derive(Clone)]
enum SpotAction {
    Shell(String),
    Host(u32, u32),
    WebSearch(String),
    CopyCalc,
}

#[derive(Clone)]
struct SpotResult {
    section: &'static str,
    title: String,
    subtitle: String,
    icon_path: Option<String>,
    badge_color: (f32, f32, f32),
    badge_glyph: &'static str,
    action: SpotAction,
}

struct SpotlightState {
    config: GlassConfig,
    dpi: f32,
    query: String,
    mode_filter: u8, // 0 = All, 1 = Apps, 2 = Files, 3 = Actions
    selected_idx: usize,
    hover_item: i32,
    hover_orb: i32,
    screen_x: i32,
    screen_y: i32,
    win_w: i32,
    win_h: i32,
    anim_start: Instant,
    installed_apps: Vec<InstalledAppEntry>,
    user_files: Vec<(String, PathBuf)>,
    icon_cache: HashMap<String, Option<Vec<u8>>>,
    backdrop: Option<(u32, u32, Vec<u8>)>,
    canvas: Option<GlassCanvas>,
}

pub struct SpotlightWindow {
    pub hwnd: HWND,
    state_ptr: *mut SpotlightState,
}

fn scan_recent_user_files() -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    for dir in [user_downloads_dir(), user_desktop_dir(), user_documents_dir()]
        .into_iter()
        .flatten()
    {
        if let Ok(rd) = fs::read_dir(&dir) {
            for entry in rd.flatten().take(40) {
                let p = entry.path();
                if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                    if !name.starts_with('.') && !name.eq_ignore_ascii_case("desktop.ini") {
                        out.push((name.to_string(), p));
                    }
                }
            }
        }
    }
    out
}

impl SpotlightWindow {
    pub fn new(config: GlassConfig, dpi: f32) -> Option<Self> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            CLASS_REG.get_or_init(|| {
                let wc = WNDCLASSW {
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(spotlight_wnd_proc),
                    hInstance: hinst,
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: SPOTLIGHT_CLASS,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
            });

            let win_w = s(680.0, dpi) as i32;
            let win_h = s(446.0, dpi) as i32;
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                SPOTLIGHT_CLASS,
                w!("GlassForge Spotlight"),
                WS_POPUP,
                0,
                0,
                win_w,
                win_h,
                None,
                None,
                hinst,
                None,
            )
            .ok()?;

            let state_ptr = Box::into_raw(Box::new(SpotlightState {
                config,
                dpi,
                query: String::new(),
                mode_filter: 0,
                selected_idx: 0,
                hover_item: -1,
                hover_orb: -1,
                screen_x: 0,
                screen_y: 0,
                win_w,
                win_h,
                anim_start: Instant::now(),
                installed_apps: Vec::new(),
                user_files: Vec::new(),
                icon_cache: HashMap::new(),
                backdrop: None,
                canvas: GlassCanvas::new().ok(),
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            Some(Self { hwnd, state_ptr })
        }
    }

    pub fn is_visible(&self) -> bool {
        unsafe { IsWindowVisible(self.hwnd).as_bool() }
    }

    pub fn toggle(&self, config: GlassConfig) {
        unsafe {
            if self.is_visible() {
                self.hide();
                return;
            }
            let st = &mut *self.state_ptr;
            st.config = config;
            st.query.clear();
            st.mode_filter = 0;
            st.selected_idx = 0;
            st.hover_item = -1;
            st.hover_orb = -1;
            if st.installed_apps.is_empty() {
                st.installed_apps = discover_installed_apps();
            }
            st.user_files = scan_recent_user_files();

            let mon = get_primary_monitor_info();
            let dpi = mon.dpi_scale.clamp(1.0, 2.5);
            st.dpi = dpi;
            let win_w = s(680.0, dpi) as i32;
            let win_h = s(446.0, dpi) as i32;
            let x = mon.full_rect.left + (mon.width - win_w) / 2;
            let y = mon.full_rect.top + (mon.height as f32 * 0.17).round() as i32;
            st.screen_x = x;
            st.screen_y = y;
            st.win_w = win_w;
            st.win_h = win_h;

            st.backdrop =
                capture_blurred_desktop_bgra(x, y, win_w, win_h, config.blur_sigma.max(26), 1.16);
            st.anim_start = Instant::now();

            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, win_w, win_h, SWP_NOACTIVATE);
            render_spotlight(self.hwnd, st, 0.10);
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            glassforge_common::system::force_foreground_window(self.hwnd);
            let _ = SetTimer(self.hwnd, TIMER_SPOT_ANIM, 16, None);
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_SPOT_ANIM);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    pub fn update_config(&self, config: GlassConfig) {
        unsafe {
            if !self.state_ptr.is_null() {
                let st = &mut *self.state_ptr;
                st.config = config;
                if self.is_visible() {
                    render_spotlight(self.hwnd, st, 1.0);
                }
            }
        }
    }
}

impl Drop for SpotlightWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_invalid() {
                let _ = KillTimer(self.hwnd, TIMER_SPOT_ANIM);
                SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
                let _ = DestroyWindow(self.hwnd);
            }
            if !self.state_ptr.is_null() {
                drop(Box::from_raw(self.state_ptr));
                self.state_ptr = std::ptr::null_mut();
            }
        }
    }
}

fn build_results(st: &SpotlightState) -> (Option<CalcResult>, Vec<SpotResult>) {
    let q = st.query.trim();
    if q.is_empty() && st.mode_filter == 0 {
        return (None, Vec::new());
    }
    let ql = q.to_ascii_lowercase();
    let calc = if q.is_empty() { None } else { evaluate_math_or_conversion(q) };
    let mut out = Vec::<SpotResult>::with_capacity(10);

    // 1. Live Calculator / Unit Conversion at top
    if st.mode_filter == 0 {
        if let Some(c) = &calc {
            out.push(SpotResult {
                section: "CALCULATOR",
                title: c.headline.clone(),
                subtitle: c.detail.clone(),
                icon_path: None,
                badge_color: (0.98, 0.56, 0.12),
                badge_glyph: "=",
                action: SpotAction::CopyCalc,
            });
        }
    }

    // 2. Installed Windows Applications
    if st.mode_filter == 0 || st.mode_filter == 1 {
        let mut app_hits: Vec<(&InstalledAppEntry, bool)> = st
            .installed_apps
            .iter()
            .filter_map(|a| {
                if ql.is_empty() {
                    return Some((a, true));
                }
                let al = a.name.to_ascii_lowercase();
                if al.starts_with(&ql) {
                    Some((a, true))
                } else if al.contains(&ql) {
                    Some((a, false))
                } else {
                    None
                }
            })
            .collect();
        app_hits.sort_by_key(|(_, starts)| !*starts);
        let lim = if st.mode_filter == 1 { 8 } else { 4 };
        for (app, _) in app_hits.into_iter().take(lim) {
            out.push(SpotResult {
                section: "APPLICATIONS",
                title: app.name.clone(),
                subtitle: "Application — Open".to_string(),
                icon_path: Some(app.path.clone()),
                badge_color: (0.06, 0.48, 0.98),
                badge_glyph: "⌘",
                action: SpotAction::Shell(app.path.clone()),
            });
        }
    }

    // 3. System Settings & GlassForge Actions
    if st.mode_filter == 0 || st.mode_filter == 3 {
        let sys_actions: &[(&str, &str, SpotAction)] = &[
            ("Dark Mode / Light Mode", "Toggle Appearance Theme", SpotAction::Host(HOST_ACTION_TOGGLE_THEME, 0)),
            ("Stage Manager", "Toggle macOS Stage Manager", SpotAction::Host(HOST_ACTION_TOGGLE_STAGE_MANAGER, 0)),
            ("Mission Control", "Overview of All Open Windows", SpotAction::Host(HOST_ACTION_OPEN_MISSION_CONTROL, 0)),
            ("Apps Launcher", "Open macOS 26 Tahoe Applications Card", SpotAction::Host(HOST_ACTION_OPEN_LAUNCHPAD, 0)),
            ("About This Mac", "Hardware, Chip, Memory & Display", SpotAction::Host(HOST_ACTION_OPEN_ABOUT_MAC, 0)),
            ("GlassForge Studio", "Open Liquid Glass Workbench", SpotAction::Host(HOST_ACTION_OPEN_STUDIO, 0)),
            ("Auto-hide Dock", "Toggle Dock Automatically Hide", SpotAction::Host(HOST_ACTION_TOGGLE_DOCK_AUTOHIDE, 0)),
            ("Focus / Do Not Disturb", "Toggle Focus Mode", SpotAction::Host(HOST_ACTION_TOGGLE_FOCUS, 0)),
            ("Transparent Menu Bar", "Toggle Frosted vs Tahoe Clear Bar", SpotAction::Host(HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT, 0)),
            ("Clear Glass Preset", "Switch to Clear Glass", SpotAction::Host(HOST_ACTION_SET_PRESET, PRESET_CLEAR)),
            ("Tinted Mist Preset", "Switch to Tinted Mist", SpotAction::Host(HOST_ACTION_SET_PRESET, PRESET_TINTED)),
            ("Midnight Glass Preset", "Switch to Midnight Glass", SpotAction::Host(HOST_ACTION_SET_PRESET, PRESET_MIDNIGHT)),
            ("Cycle Icon Style", "Default / Dark / Clear / Tinted", SpotAction::Host(HOST_ACTION_CYCLE_ICON_STYLE, 0)),
            ("Restore Windows 11 Taskbar", "Cleanly revert shell", SpotAction::Host(HOST_ACTION_RESTORE_SHELL, 0)),
        ];
        for (title, sub, act) in sys_actions {
            if out.len() >= 8 {
                break;
            }
            if ql.is_empty() || title.to_ascii_lowercase().contains(&ql) || sub.to_ascii_lowercase().contains(&ql) {
                out.push(SpotResult {
                    section: "ACTIONS",
                    title: (*title).to_string(),
                    subtitle: (*sub).to_string(),
                    icon_path: None,
                    badge_color: (0.42, 0.46, 0.54),
                    badge_glyph: "⚡",
                    action: act.clone(),
                });
            }
        }
    }

    // 4. Real Desktop / Downloads / Documents Files
    if st.mode_filter == 0 || st.mode_filter == 2 {
        for (fname, fpath) in &st.user_files {
            if out.len() >= 8 {
                break;
            }
            if ql.is_empty() || fname.to_ascii_lowercase().contains(&ql) {
                let folder = fpath
                    .parent()
                    .and_then(|p| p.file_name())
                    .and_then(|s| s.to_str())
                    .unwrap_or("Folder");
                out.push(SpotResult {
                    section: "FILES",
                    title: fname.clone(),
                    subtitle: format!("in {}", folder),
                    icon_path: Some(fpath.to_string_lossy().to_string()),
                    badge_color: (0.18, 0.62, 0.96),
                    badge_glyph: "▤",
                    action: SpotAction::Shell(fpath.to_string_lossy().to_string()),
                });
            }
        }
    }

    // 5. Web Search fallback
    if !q.is_empty() && out.len() < 8 {
        out.push(SpotResult {
            section: "SEARCH THE WEB",
            title: format!("Search Google for \"{}\"", q),
            subtitle: "Open in Default Browser".to_string(),
            icon_path: None,
            badge_color: (0.04, 0.52, 0.98),
            badge_glyph: "◎",
            action: SpotAction::WebSearch(q.to_string()),
        });
    }

    (calc, out)
}

/// Computes the 4 signature macOS 26 Tahoe circular Spotlight quick-mode orbs (`21:05`):
/// `[Apps, Files, Actions, Calc]` floating seamlessly to the right of the compact Spotlight pill!
fn compute_tahoe_mode_orbs(wf: f32, pad: f32, bar_h: f32, dpi: f32) -> (D2D_RECT_F, [D2D_RECT_F; 4]) {
    let orb_d = s(44.0, dpi);
    let gap = s(8.0, dpi);
    let orbs_total = orb_d * 4.0 + gap * 3.0;
    let pill_w = (wf - pad * 2.0 - orbs_total - s(12.0, dpi)).max(s(320.0, dpi));
    let pill = D2D_RECT_F {
        left: pad,
        top: pad,
        right: pad + pill_w,
        bottom: pad + bar_h,
    };
    let oy = pad + (bar_h - orb_d) * 0.5;
    let mut ox = pill.right + s(12.0, dpi);
    let mut orbs = [D2D_RECT_F::default(); 4];
    for orb in &mut orbs {
        *orb = D2D_RECT_F {
            left: ox,
            top: oy,
            right: ox + orb_d,
            bottom: oy + orb_d,
        };
        ox += orb_d + gap;
    }
    (pill, orbs)
}

fn get_cached_icon<'a>(st: &'a mut SpotlightState, path: &str) -> Option<&'a Vec<u8>> {
    if !st.icon_cache.contains_key(path) {
        let px = extract_shell_icon_bgra(path, 48);
        st.icon_cache.insert(path.to_string(), px);
    }
    st.icon_cache.get(path).and_then(|o| o.as_ref())
}

fn row_rects(card: D2D_RECT_F, count: usize, dpi: f32) -> Vec<D2D_RECT_F> {
    let split_x = card.left + (card.right - card.left) * 0.46;
    let mut y = card.top + s(64.0, dpi);
    let rh = s(36.0, dpi);
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        out.push(D2D_RECT_F {
            left: card.left + s(10.0, dpi),
            top: y,
            right: split_x - s(8.0, dpi),
            bottom: y + rh,
        });
        y += rh + s(3.0, dpi);
    }
    out
}

fn render_spotlight(hwnd: HWND, st: &mut SpotlightState, anim_p: f32) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi;
    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let slide_y = ((1.0 - ease) * -s(8.0, dpi)).round() as i32;
    let alpha_u8 = (ease * 255.0).round().clamp(20.0, 255.0) as u8;

    let (calc, results) = build_results(st);
    let expanded = !results.is_empty();
    let pad = s(18.0, dpi);
    let bar_h = s(56.0, dpi);
    let card_h = if expanded {
        (bar_h + s(16.0, dpi) + (results.len() as f32) * s(39.0, dpi) + s(18.0, dpi))
            .clamp(s(268.0, dpi), hf - pad * 2.0)
    } else {
        bar_h
    };
    let (compact_pill, orbs) = compute_tahoe_mode_orbs(wf, pad, bar_h, dpi);
    let card = if expanded {
        D2D_RECT_F {
            left: pad,
            top: pad,
            right: wf - pad,
            bottom: pad + card_h,
        }
    } else {
        compact_pill
    };
    let rects = if expanded {
        row_rects(card, results.len(), dpi)
    } else {
        Vec::new()
    };

    // Pre-warm icons before borrowing canvas mutably
    for r in &results {
        if let Some(p) = &r.icon_path {
            let _ = get_cached_icon(st, p);
        }
    }

    let Some(canvas) = st.canvas.as_mut() else {
        return;
    };
    if !canvas.begin_draw(w, h) {
        return;
    }

    let bmp_opt = st
        .backdrop
        .as_ref()
        .and_then(|(bw, bh, px)| canvas.create_bitmap_from_bgra(*bw, *bh, px));
    let full_rc = D2D_RECT_F { left: 0.0, top: 0.0, right: wf, bottom: hf };
    let is_dark = st.config.effective_is_dark();
    let (tr, tg, tb) = if is_dark { (0.95, 0.96, 0.98) } else { (0.09, 0.10, 0.13) };
    let (mr, mg, mb) = if is_dark { (0.68, 0.72, 0.78) } else { (0.40, 0.43, 0.49) };
    let (ar, ag, ab) = st.config.accent_rgb_f(false);

    // Authentic macOS 26 Tahoe Spotlight (`21:05`): stadium pill + 4 floating circular mode orbs when compact,
    // expanding smoothly into a unified rounded Liquid Glass results sheet!
    let card_r = if expanded { s(20.0, dpi) } else { bar_h * 0.5 };
    canvas.draw_tahoe_liquid_glass(
        card,
        card_r,
        &st.config,
        bmp_opt.as_ref().map(|b| (b, full_rc)),
        if is_dark { 2.25 } else { 2.65 },
        true,
        dpi,
    );

    // 4 Floating Liquid Glass Mode Orbs (`21:05`: Apps, Files, Actions, Calc)
    if !expanded {
        let orb_glyphs = ["⌘", "▤", "⚡", "="];
        for (oi, orc) in orbs.iter().enumerate() {
            let orad = (orc.right - orc.left) * 0.5;
            let hov = st.hover_orb == oi as i32;
            canvas.draw_tahoe_liquid_glass(
                *orc,
                orad,
                &st.config,
                bmp_opt.as_ref().map(|b| (b, full_rc)),
                if hov { 2.95 } else if is_dark { 2.15 } else { 2.55 },
                true,
                dpi,
            );
            if let (Ok(ob), Ok(ofmt)) = (
                canvas.solid_brush(
                    if hov { ar } else { tr },
                    if hov { ag } else { tg },
                    if hov { ab } else { tb },
                    0.94,
                ),
                canvas.text_format(w!("Segoe UI Variable Display"), s(16.0, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
            ) {
                canvas.draw_text(orb_glyphs[oi], &ofmt, *orc, &ob);
            }
        }
    }

    if let (
        Ok(text_b),
        Ok(muted_b),
        Ok(white_b),
        Ok(accent_b),
        Ok(sep_b),
        Ok(search_fmt),
        Ok(row_fmt),
        Ok(sub_fmt),
        Ok(big_fmt),
        Ok(center_fmt),
        Ok(hint_fmt),
    ) = (
        canvas.solid_brush(tr, tg, tb, 0.96),
        canvas.solid_brush(mr, mg, mb, 0.84),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.98),
        canvas.solid_brush(ar, ag, ab, 0.96),
        canvas.solid_brush(tr, tg, tb, if is_dark { 0.16 } else { 0.11 }),
        canvas.text_format(w!("Segoe UI Variable Display"), s(22.0, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(12.5, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(10.5, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Display"), s(28.0, dpi), DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(12.0, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(13.0, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
    ) {
        // Left Magnifying Glass (`08:40`)
        let bar_cy = card.top + bar_h * 0.5;
        draw_magnifying_glass(canvas, card.left + s(27.0, dpi), bar_cy, s(21.0, dpi), &muted_b, 2.0 * dpi);

        // Search input + blinking caret + inline hint (`= 26.46 pounds` or `— Open`)
        let text_rc = D2D_RECT_F {
            left: card.left + s(50.0, dpi),
            top: card.top,
            right: card.right - s(56.0, dpi),
            bottom: card.top + bar_h,
        };
        if st.query.is_empty() {
            let ph = match st.mode_filter {
                1 => "Applications",
                2 => "Files",
                3 => "Actions",
                _ => "Spotlight Search",
            };
            canvas.draw_text(ph, &search_fmt, text_rc, &muted_b);
            unsafe {
                canvas.rt.DrawLine(
                    D2D_POINT_2F { x: text_rc.left - s(1.0, dpi), y: card.top + s(14.0, dpi) },
                    D2D_POINT_2F { x: text_rc.left - s(1.0, dpi), y: card.top + bar_h - s(14.0, dpi) },
                    &accent_b,
                    2.0 * dpi,
                    None,
                );
            }
        } else {
            let disp = format!("{}|", st.query);
            canvas.draw_text(&disp, &search_fmt, text_rc, &text_b);
            if let Some(c) = &calc {
                canvas.draw_text(&c.inline_hint, &hint_fmt, text_rc, &muted_b);
            } else if let Some(top_hit) = results.first() {
                let htxt = format!("— {}", top_hit.title);
                canvas.draw_text(&htxt, &hint_fmt, text_rc, &muted_b);
            }
        }

        // Right-side Top-Hit App Icon Badge in search bar (`08:50`, `08:53`)
        if let Some(top_hit) = results.first() {
            let ic_sz = s(30.0, dpi);
            let ic_rc = D2D_RECT_F {
                left: card.right - s(16.0, dpi) - ic_sz,
                top: bar_cy - ic_sz * 0.5,
                right: card.right - s(16.0, dpi),
                bottom: bar_cy + ic_sz * 0.5,
            };
            let mut drew = false;
            if let Some(p) = &top_hit.icon_path {
                if let Some(Some(px)) = st.icon_cache.get(p) {
                    if let Some(bmp) = canvas.create_bitmap_from_bgra(48, 48, px) {
                        unsafe {
                            canvas.rt.DrawBitmap(&bmp, Some(&ic_rc), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                        }
                        drew = true;
                    }
                }
            }
            if !drew {
                let (cr, cg, cb) = top_hit.badge_color;
                if let Ok(bg) = canvas.solid_brush(cr, cg, cb, 0.94) {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: ic_rc, radiusX: s(7.0, dpi), radiusY: s(7.0, dpi) }, &bg);
                    }
                }
                canvas.draw_text(top_hit.badge_glyph, &center_fmt, ic_rc, &white_b);
            }
        }

        // Expanded Split Results Pane (Left: ranked list, Right: rich preview / big calc answer!)
        if expanded {
            let div_y = card.top + bar_h;
            let split_x = card.left + (card.right - card.left) * 0.46;
            unsafe {
                canvas.rt.DrawLine(D2D_POINT_2F { x: card.left, y: div_y }, D2D_POINT_2F { x: card.right, y: div_y }, &sep_b, 1.0, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: split_x, y: div_y }, D2D_POINT_2F { x: split_x, y: card.bottom }, &sep_b, 1.0, None);
            }

            for (i, (item, r)) in results.iter().zip(rects.iter()).enumerate() {
                let sel = i == st.selected_idx || st.hover_item == i as i32;
                if sel {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT { rect: *r, radiusX: s(7.0, dpi), radiusY: s(7.0, dpi) },
                            &accent_b,
                        );
                    }
                }
                let ic_sz = s(22.0, dpi);
                let ic_rc = D2D_RECT_F {
                    left: r.left + s(7.0, dpi),
                    top: (r.top + r.bottom - ic_sz) * 0.5,
                    right: r.left + s(7.0, dpi) + ic_sz,
                    bottom: (r.top + r.bottom + ic_sz) * 0.5,
                };
                let mut drew = false;
                if let Some(p) = &item.icon_path {
                    if let Some(Some(px)) = st.icon_cache.get(p) {
                        if let Some(bmp) = canvas.create_bitmap_from_bgra(48, 48, px) {
                            unsafe {
                                canvas.rt.DrawBitmap(&bmp, Some(&ic_rc), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                            }
                            drew = true;
                        }
                    }
                }
                if !drew {
                    let (cr, cg, cb) = item.badge_color;
                    if let Ok(bg) = canvas.solid_brush(cr, cg, cb, 0.94) {
                        unsafe {
                            canvas.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: ic_rc, radiusX: s(5.0, dpi), radiusY: s(5.0, dpi) }, &bg);
                        }
                    }
                    canvas.draw_text(item.badge_glyph, &center_fmt, ic_rc, &white_b);
                }

                let fg = if sel { &white_b } else { &text_b };
                let sfg = if sel { &white_b } else { &muted_b };
                canvas.draw_text(
                    &item.title,
                    &row_fmt,
                    D2D_RECT_F { left: ic_rc.right + s(8.0, dpi), top: r.top + s(2.0, dpi), right: r.right - s(8.0, dpi), bottom: r.top + s(19.0, dpi) },
                    fg,
                );
                canvas.draw_text(
                    &item.subtitle,
                    &sub_fmt,
                    D2D_RECT_F { left: ic_rc.right + s(8.0, dpi), top: r.top + s(18.0, dpi), right: r.right - s(8.0, dpi), bottom: r.bottom - s(2.0, dpi) },
                    sfg,
                );
            }

            // Right-hand Detail / Big Calculator Preview Card (`08:53`)
            let sel_item = results
                .get(st.selected_idx.min(results.len().saturating_sub(1)))
                .unwrap_or(&results[0]);
            let p_rc = D2D_RECT_F {
                left: split_x + s(16.0, dpi),
                top: div_y + s(16.0, dpi),
                right: card.right - s(16.0, dpi),
                bottom: card.bottom - s(16.0, dpi),
            };
            let pcx = (p_rc.left + p_rc.right) * 0.5;
            let big_ic = s(62.0, dpi);
            let big_ic_rc = D2D_RECT_F {
                left: pcx - big_ic * 0.5,
                top: p_rc.top + s(10.0, dpi),
                right: pcx + big_ic * 0.5,
                bottom: p_rc.top + s(10.0, dpi) + big_ic,
            };
            let mut drew_big = false;
            if let Some(p) = &sel_item.icon_path {
                if let Some(Some(px)) = st.icon_cache.get(p) {
                    if let Some(bmp) = canvas.create_bitmap_from_bgra(48, 48, px) {
                        unsafe {
                            canvas.rt.DrawBitmap(&bmp, Some(&big_ic_rc), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                        }
                        drew_big = true;
                    }
                }
            }
            if !drew_big {
                let (cr, cg, cb) = sel_item.badge_color;
                if let Ok(bg) = canvas.solid_brush(cr, cg, cb, 0.94) {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: big_ic_rc, radiusX: s(15.0, dpi), radiusY: s(15.0, dpi) }, &bg);
                    }
                }
                canvas.draw_text(sel_item.badge_glyph, &big_fmt, big_ic_rc, &white_b);
            }

            canvas.draw_text(
                sel_item.section,
                &center_fmt,
                D2D_RECT_F { left: p_rc.left, top: big_ic_rc.bottom + s(10.0, dpi), right: p_rc.right, bottom: big_ic_rc.bottom + s(26.0, dpi) },
                &muted_b,
            );
            canvas.draw_text(
                &sel_item.title,
                &big_fmt,
                D2D_RECT_F { left: p_rc.left, top: big_ic_rc.bottom + s(28.0, dpi), right: p_rc.right, bottom: big_ic_rc.bottom + s(66.0, dpi) },
                &text_b,
            );
            canvas.draw_text(
                &sel_item.subtitle,
                &center_fmt,
                D2D_RECT_F { left: p_rc.left, top: big_ic_rc.bottom + s(68.0, dpi), right: p_rc.right, bottom: big_ic_rc.bottom + s(88.0, dpi) },
                &muted_b,
            );
        }
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y + slide_y, alpha_u8);
}

fn execute_result(res: &SpotResult) {
    match &res.action {
        SpotAction::Shell(path) => open_shell_target(path),
        SpotAction::Host(act, param) => dispatch_host_action(*act, *param),
        SpotAction::WebSearch(q) => {
            let encoded = q.replace(' ', "+");
            open_shell_target(&format!("https://www.google.com/search?q={}", encoded));
        }
        SpotAction::CopyCalc => {}
    }
}

fn hit(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

unsafe extern "system" fn spotlight_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SpotlightState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_SPOT_ANIM {
                let p = (st.anim_start.elapsed().as_secs_f32() / 0.15).clamp(0.0, 1.0);
                render_spotlight(hwnd, st, p);
                if p >= 1.0 {
                    let _ = KillTimer(hwnd, TIMER_SPOT_ANIM);
                }
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE && st.anim_start.elapsed().as_millis() > 260 {
                let _ = KillTimer(hwnd, TIMER_SPOT_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_CHAR => {
            let ch = wparam.0 as u32;
            if ch >= 32 && ch < 127 && st.query.len() < 48 {
                if let Some(c) = char::from_u32(ch) {
                    st.query.push(c);
                    st.selected_idx = 0;
                    render_spotlight(hwnd, st, 1.0);
                }
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            if vk == VK_ESCAPE.0 {
                let _ = KillTimer(hwnd, TIMER_SPOT_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            } else if vk == VK_BACK.0 {
                if st.query.is_empty() && st.mode_filter != 0 {
                    st.mode_filter = 0;
                } else {
                    st.query.pop();
                }
                st.selected_idx = 0;
                render_spotlight(hwnd, st, 1.0);
            } else if vk == VK_DOWN.0 {
                let (_, res) = build_results(st);
                if !res.is_empty() {
                    st.selected_idx = (st.selected_idx + 1) % res.len();
                    render_spotlight(hwnd, st, 1.0);
                }
            } else if vk == VK_UP.0 {
                let (_, res) = build_results(st);
                if !res.is_empty() {
                    st.selected_idx = if st.selected_idx == 0 { res.len() - 1 } else { st.selected_idx - 1 };
                    render_spotlight(hwnd, st, 1.0);
                }
            } else if vk == VK_RETURN.0 {
                let (_, res) = build_results(st);
                if let Some(item) = res.get(st.selected_idx) {
                    let _ = KillTimer(hwnd, TIMER_SPOT_ANIM);
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    execute_result(item);
                }
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let (_, res) = build_results(st);
            let pad = s(18.0, st.dpi);
            let bar_h = s(56.0, st.dpi);
            if !res.is_empty() {
                let card = D2D_RECT_F { left: pad, top: pad, right: st.win_w as f32 - pad, bottom: st.win_h as f32 - pad };
                let rects = row_rects(card, res.len(), st.dpi);
                let hi = rects.iter().position(|r| hit(r, x, y)).map(|i| i as i32).unwrap_or(-1);
                if hi != st.hover_item {
                    st.hover_item = hi;
                    if hi >= 0 {
                        st.selected_idx = hi as usize;
                    }
                    render_spotlight(hwnd, st, 1.0);
                }
            } else {
                let (_, orbs) = compute_tahoe_mode_orbs(st.win_w as f32, pad, bar_h, st.dpi);
                let ho = orbs.iter().position(|r| hit(r, x, y)).map(|i| i as i32).unwrap_or(-1);
                if ho != st.hover_orb {
                    st.hover_orb = ho;
                    render_spotlight(hwnd, st, 1.0);
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let (_, res) = build_results(st);
            let pad = s(18.0, st.dpi);
            let bar_h = s(56.0, st.dpi);
            let expanded = !res.is_empty();
            let card_h = if expanded {
                (bar_h + s(16.0, st.dpi) + (res.len() as f32) * s(39.0, st.dpi) + s(18.0, st.dpi))
                    .clamp(s(220.0, st.dpi), st.win_h as f32 - pad * 2.0)
            } else {
                bar_h
            };
            let (compact_pill, orbs) = compute_tahoe_mode_orbs(st.win_w as f32, pad, bar_h, st.dpi);
            if !expanded {
                if let Some(oi) = orbs.iter().position(|r| hit(r, x, y)) {
                    match oi {
                        0 => {
                            st.mode_filter = 1; // Apps mode
                            st.selected_idx = 0;
                            render_spotlight(hwnd, st, 1.0);
                        }
                        1 => {
                            st.mode_filter = 2; // Files mode
                            st.selected_idx = 0;
                            render_spotlight(hwnd, st, 1.0);
                        }
                        2 => {
                            st.mode_filter = 3; // Actions mode
                            st.selected_idx = 0;
                            render_spotlight(hwnd, st, 1.0);
                        }
                        _ => {
                            // Calculator quick-entry
                            st.query = "12 kg to lb".to_string();
                            st.mode_filter = 0;
                            st.selected_idx = 0;
                            render_spotlight(hwnd, st, 1.0);
                        }
                    }
                    return LRESULT(0);
                }
            }
            let card = if expanded {
                D2D_RECT_F { left: pad, top: pad, right: st.win_w as f32 - pad, bottom: pad + card_h }
            } else {
                compact_pill
            };
            if expanded {
                let rects = row_rects(card, res.len(), st.dpi);
                if let Some(ii) = rects.iter().position(|r| hit(r, x, y)) {
                    if let Some(item) = res.get(ii) {
                        let _ = KillTimer(hwnd, TIMER_SPOT_ANIM);
                        let _ = ShowWindow(hwnd, SW_HIDE);
                        execute_result(item);
                        return LRESULT(0);
                    }
                }
            }
            if !hit(&card, x, y) {
                let _ = KillTimer(hwnd, TIMER_SPOT_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spotlight_math_and_unit_conversions_work() {
        let r = evaluate_math_or_conversion("12 kg to pounds").unwrap();
        assert!(r.headline.starts_with("26.45"), "got {}", r.headline);

        let r2 = evaluate_math_or_conversion("(128 + 64) * 3").unwrap();
        assert_eq!(r2.headline, "576");

        let r3 = evaluate_math_or_conversion("72 f to c").unwrap();
        assert!(r3.headline.starts_with("22.22"), "got {}", r3.headline);

        let r4 = evaluate_math_or_conversion("15% of 240").unwrap();
        assert_eq!(r4.headline, "36");
    }
}
