use std::sync::OnceLock;
use std::time::Instant;

use glassforge_common::graphics::{capture_blurred_desktop_bgra, GlassCanvas};
use glassforge_common::taskbar::get_primary_monitor_info;
use glassforge_common::{
    GlassConfig, HOST_ACTION_CYCLE_ICON_STYLE, HOST_ACTION_OPEN_STUDIO, HOST_ACTION_RESTORE_SHELL,
    HOST_ACTION_SET_PRESET, HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT, HOST_ACTION_TOGGLE_THEME,
    PRESET_CLEAR, PRESET_MIDNIGHT, PRESET_TINTED,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{D2D1_ELLIPSE, D2D1_ROUNDED_RECT};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VK_BACK, VK_DOWN, VK_ESCAPE, VK_RETURN, VK_UP,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, IsWindowVisible, KillTimer,
    LoadCursorW, RegisterClassW, SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE,
    SW_HIDE, SW_SHOW, WA_INACTIVE, WM_ACTIVATE, WM_CHAR, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE,
    WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::dispatch_host_action;

const SPOTLIGHT_CLASS: PCWSTR = w!("GlassForgeSpotlightWnd");
const TIMER_SPOT_ANIM: usize = 501;
static CLASS_REG: OnceLock<()> = OnceLock::new();

#[derive(Clone, Copy, PartialEq, Eq)]
enum SpotMode {
    All,
    Apps,
    Files,
    Glass,
    System,
}

#[derive(Clone)]
struct SpotEntry {
    title: &'static str,
    subtitle: &'static str,
    category: SpotMode,
    badge_color: (f32, f32, f32),
    badge_glyph: &'static str,
    action: SpotAction,
}

#[derive(Clone, Copy)]
enum SpotAction {
    Shell(&'static str),
    Host(u32, u32),
}

fn catalog() -> Vec<SpotEntry> {
    vec![
        // Applications (matching Tahoe 26 Applications grid `frame_02_38.2s.png`)
        SpotEntry {
            title: "Finder",
            subtitle: "Windows File Explorer",
            category: SpotMode::Apps,
            badge_color: (0.14, 0.56, 0.98),
            badge_glyph: "F",
            action: SpotAction::Shell("explorer.exe"),
        },
        SpotEntry {
            title: "Safari / Edge",
            subtitle: "Web Browser",
            category: SpotMode::Apps,
            badge_color: (0.06, 0.64, 0.94),
            badge_glyph: "◎",
            action: SpotAction::Shell("msedge.exe"),
        },
        SpotEntry {
            title: "Terminal",
            subtitle: "Windows Terminal / PowerShell",
            category: SpotMode::Apps,
            badge_color: (0.14, 0.16, 0.20),
            badge_glyph: ">_",
            action: SpotAction::Shell("wt.exe"),
        },
        SpotEntry {
            title: "Notes",
            subtitle: "Notepad",
            category: SpotMode::Apps,
            badge_color: (0.96, 0.72, 0.10),
            badge_glyph: "≡",
            action: SpotAction::Shell("notepad.exe"),
        },
        SpotEntry {
            title: "System Settings",
            subtitle: "Windows 11 Settings",
            category: SpotMode::Apps,
            badge_color: (0.48, 0.51, 0.56),
            badge_glyph: "⚙",
            action: SpotAction::Shell("ms-settings:"),
        },
        SpotEntry {
            title: "Activity Monitor",
            subtitle: "Task Manager",
            category: SpotMode::Apps,
            badge_color: (0.16, 0.72, 0.36),
            badge_glyph: "∿",
            action: SpotAction::Shell("taskmgr.exe"),
        },
        SpotEntry {
            title: "Calculator",
            subtitle: "Desktop Utility",
            category: SpotMode::Apps,
            badge_color: (0.96, 0.48, 0.12),
            badge_glyph: "±",
            action: SpotAction::Shell("calc.exe"),
        },
        SpotEntry {
            title: "GlassForge Studio",
            subtitle: "Liquid Glass Workbench",
            category: SpotMode::Apps,
            badge_color: (0.0, 0.48, 1.0),
            badge_glyph: "◈",
            action: SpotAction::Host(HOST_ACTION_OPEN_STUDIO, 0),
        },
        // Files
        SpotEntry {
            title: "Desktop",
            subtitle: "User Desktop Folder",
            category: SpotMode::Files,
            badge_color: (0.20, 0.64, 0.96),
            badge_glyph: "▢",
            action: SpotAction::Shell("shell:Desktop"),
        },
        SpotEntry {
            title: "Downloads",
            subtitle: "Recent Downloaded Files",
            category: SpotMode::Files,
            badge_color: (0.12, 0.54, 0.94),
            badge_glyph: "↓",
            action: SpotAction::Shell("shell:Downloads"),
        },
        SpotEntry {
            title: "Documents",
            subtitle: "Personal Documents",
            category: SpotMode::Files,
            badge_color: (0.22, 0.58, 0.92),
            badge_glyph: "▤",
            action: SpotAction::Shell("shell:Personal"),
        },
        SpotEntry {
            title: "Trash",
            subtitle: "Windows Recycle Bin",
            category: SpotMode::Files,
            badge_color: (0.50, 0.54, 0.58),
            badge_glyph: "⌫",
            action: SpotAction::Shell("shell:RecycleBinFolder"),
        },
        // Glass Controls
        SpotEntry {
            title: "Preset: Clear Glass",
            subtitle: "All-clear luminous macOS Tahoe 26 glass",
            category: SpotMode::Glass,
            badge_color: (0.0, 0.48, 1.0),
            badge_glyph: "✦",
            action: SpotAction::Host(HOST_ACTION_SET_PRESET, PRESET_CLEAR),
        },
        SpotEntry {
            title: "Preset: Tinted Mist",
            subtitle: "Soft tinted translucent layers",
            category: SpotMode::Glass,
            badge_color: (0.20, 0.68, 0.88),
            badge_glyph: "◐",
            action: SpotAction::Host(HOST_ACTION_SET_PRESET, PRESET_TINTED),
        },
        SpotEntry {
            title: "Preset: Midnight Glass",
            subtitle: "Deep smoked obsidian Liquid Glass",
            category: SpotMode::Glass,
            badge_color: (0.18, 0.22, 0.30),
            badge_glyph: "☾",
            action: SpotAction::Host(HOST_ACTION_SET_PRESET, PRESET_MIDNIGHT),
        },
        SpotEntry {
            title: "Cycle Icon Style",
            subtitle: "Default / Dark / Clear / Tinted Dock Icons",
            category: SpotMode::Glass,
            badge_color: (0.68, 0.32, 0.88),
            badge_glyph: "❖",
            action: SpotAction::Host(HOST_ACTION_CYCLE_ICON_STYLE, 0),
        },
        SpotEntry {
            title: "Toggle Light / Dark Glass",
            subtitle: "Switch Tahoe appearance theme",
            category: SpotMode::Glass,
            badge_color: (0.36, 0.42, 0.52),
            badge_glyph: "◑",
            action: SpotAction::Host(HOST_ACTION_TOGGLE_THEME, 0),
        },
        SpotEntry {
            title: "Toggle Transparent Menu Bar",
            subtitle: "Switch Tahoe Clear vs Frosted Menu Bar",
            category: SpotMode::Glass,
            badge_color: (0.0, 0.56, 0.90),
            badge_glyph: "▔",
            action: SpotAction::Host(HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT, 0),
        },
        // System Actions
        SpotEntry {
            title: "Wi-Fi & Network",
            subtitle: "Open Network Settings",
            category: SpotMode::System,
            badge_color: (0.0, 0.48, 1.0),
            badge_glyph: "ᯤ",
            action: SpotAction::Shell("ms-settings:network-wifi"),
        },
        SpotEntry {
            title: "Sound & Output",
            subtitle: "Open Sound Settings",
            category: SpotMode::System,
            badge_color: (0.96, 0.24, 0.38),
            badge_glyph: "♫",
            action: SpotAction::Shell("ms-settings:sound"),
        },
        SpotEntry {
            title: "Bluetooth Devices",
            subtitle: "Open Bluetooth Settings",
            category: SpotMode::System,
            badge_color: (0.04, 0.44, 0.92),
            badge_glyph: "B",
            action: SpotAction::Shell("ms-settings:bluetooth"),
        },
        SpotEntry {
            title: "Restore Windows 11 Taskbar",
            subtitle: "Cleanly revert shell to native Windows 11",
            category: SpotMode::System,
            badge_color: (0.86, 0.20, 0.24),
            badge_glyph: "↺",
            action: SpotAction::Host(HOST_ACTION_RESTORE_SHELL, 0),
        },
    ]
}

struct SpotlightState {
    config: GlassConfig,
    dpi: f32,
    query: String,
    mode: SpotMode,
    expanded: bool,
    selected_idx: usize,
    hover_orb: i32,
    hover_item: i32,
    screen_x: i32,
    screen_y: i32,
    win_w: i32,
    win_h: i32,
    anim_start: Instant,
    backdrop: Option<(u32, u32, Vec<u8>)>,
    canvas: Option<GlassCanvas>,
}

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

pub struct SpotlightWindow {
    pub hwnd: HWND,
    state_ptr: *mut SpotlightState,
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
            let win_h = s(430.0, dpi) as i32;
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                SPOTLIGHT_CLASS,
                w!("GlassForge Tahoe Spotlight"),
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
                mode: SpotMode::All,
                expanded: false,
                selected_idx: 0,
                hover_orb: -1,
                hover_item: -1,
                screen_x: 0,
                screen_y: 0,
                win_w,
                win_h,
                anim_start: Instant::now(),
                backdrop: None,
                canvas: GlassCanvas::new().ok(),
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            Some(Self { hwnd, state_ptr })
        }
    }

    pub fn toggle(&self, config: GlassConfig) {
        unsafe {
            if IsWindowVisible(self.hwnd).as_bool() {
                self.hide();
                return;
            }
            let st = &mut *self.state_ptr;
            st.config = config;
            st.query.clear();
            st.mode = SpotMode::All;
            st.expanded = false;
            st.selected_idx = 0;
            st.hover_orb = -1;
            st.hover_item = -1;

            let mon = get_primary_monitor_info();
            let dpi = mon.dpi_scale.clamp(1.0, 2.5);
            st.dpi = dpi;
            let win_w = s(680.0, dpi) as i32;
            let win_h = s(430.0, dpi) as i32;
            let x = mon.full_rect.left + (mon.width - win_w) / 2;
            let y = mon.full_rect.top + (mon.height as f32 * 0.16).round() as i32;
            st.screen_x = x;
            st.screen_y = y;
            st.win_w = win_w;
            st.win_h = win_h;

            st.backdrop = capture_blurred_desktop_bgra(
                x,
                y,
                win_w,
                win_h,
                config.blur_sigma.max(26),
                1.18,
            );
            st.anim_start = Instant::now();

            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, win_w, win_h, SWP_NOACTIVATE);
            render_spotlight(self.hwnd, st, 0.08);
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            let _ = SetForegroundWindow(self.hwnd);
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
                if IsWindowVisible(self.hwnd).as_bool() {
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

fn filtered_entries(st: &SpotlightState) -> Vec<SpotEntry> {
    let q = st.query.trim().to_ascii_lowercase();
    catalog()
        .into_iter()
        .filter(|e| {
            let mode_ok = st.mode == SpotMode::All || e.category == st.mode;
            let q_ok = q.is_empty()
                || e.title.to_ascii_lowercase().contains(&q)
                || e.subtitle.to_ascii_lowercase().contains(&q);
            mode_ok && q_ok
        })
        .take(8)
        .collect()
}

struct SpotLayout {
    pill: D2D_RECT_F,
    orbs: [D2D_RECT_F; 4],
    panel: D2D_RECT_F,
    item_rects: Vec<D2D_RECT_F>,
}

fn compute_layout(st: &SpotlightState, count: usize) -> SpotLayout {
    let dpi = st.dpi;
    let wf = st.win_w as f32;
    let pad = s(18.0, dpi);
    let orb_d = s(50.0, dpi);
    let orb_gap = s(10.0, dpi);
    let pill_w = s(386.0, dpi);
    let total_top_w = pill_w + orb_gap + 4.0 * orb_d + 3.0 * orb_gap;
    let start_x = ((wf - total_top_w) * 0.5).max(pad);
    let top_y = pad;

    let pill = D2D_RECT_F {
        left: start_x,
        top: top_y,
        right: start_x + pill_w,
        bottom: top_y + orb_d,
    };

    let mut orbs = [D2D_RECT_F::default(); 4];
    let mut ox = pill.right + orb_gap;
    for orb in &mut orbs {
        *orb = D2D_RECT_F {
            left: ox,
            top: top_y,
            right: ox + orb_d,
            bottom: top_y + orb_d,
        };
        ox += orb_d + orb_gap;
    }

    let panel_top = pill.bottom + s(14.0, dpi);
    let panel_w = total_top_w;
    let cols = 4usize;
    let rows = ((count + cols - 1) / cols).max(1);
    let cell_h = s(92.0, dpi);
    let panel_h = s(44.0, dpi) + rows as f32 * cell_h + s(16.0, dpi);
    let panel = D2D_RECT_F {
        left: start_x,
        top: panel_top,
        right: start_x + panel_w,
        bottom: (panel_top + panel_h).min(st.win_h as f32 - pad),
    };

    let mut item_rects = Vec::with_capacity(count);
    let inner_l = panel.left + s(16.0, dpi);
    let inner_w = (panel.right - panel.left - s(32.0, dpi)).max(120.0);
    let cell_w = inner_w / cols as f32;
    for i in 0..count {
        let r = i / cols;
        let c = i % cols;
        let x0 = inner_l + c as f32 * cell_w + s(4.0, dpi);
        let y0 = panel.top + s(38.0, dpi) + r as f32 * cell_h;
        item_rects.push(D2D_RECT_F {
            left: x0,
            top: y0,
            right: x0 + cell_w - s(8.0, dpi),
            bottom: y0 + cell_h - s(6.0, dpi),
        });
    }

    SpotLayout {
        pill,
        orbs,
        panel,
        item_rects,
    }
}

fn render_spotlight(hwnd: HWND, st: &mut SpotlightState, anim_p: f32) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi;
    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let slide_y = ((1.0 - ease) * -s(10.0, dpi)).round() as i32;
    let alpha_u8 = (ease * 255.0).round().clamp(16.0, 255.0) as u8;

    let entries = filtered_entries(st);
    let show_panel = st.expanded || !st.query.is_empty() || st.mode != SpotMode::All;
    let layout = compute_layout(st, entries.len());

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
    let full_rc = D2D_RECT_F {
        left: 0.0,
        top: 0.0,
        right: wf,
        bottom: hf,
    };

    let is_dark = st.config.effective_is_dark();
    let (tr, tg, tb) = if is_dark {
        (0.95, 0.96, 0.98)
    } else {
        (0.09, 0.11, 0.15)
    };
    let (mr, mg, mb) = if is_dark {
        (0.70, 0.74, 0.80)
    } else {
        (0.36, 0.40, 0.46)
    };
    let (ar, ag, ab) = st.config.accent_rgb_f(false);

    // 1. Floating Tahoe 26 Liquid Glass Search Capsule (`t_395.0s.png`)
    let pill_r = (layout.pill.bottom - layout.pill.top) * 0.5;
    let glass_boost = if is_dark { 2.15 } else { 2.55 };
    canvas.draw_tahoe_liquid_glass(
        layout.pill,
        pill_r,
        &st.config,
        bmp_opt.as_ref().map(|b| (b, full_rc)),
        glass_boost,
        true,
        dpi,
    );

    if let (
        Ok(text_b),
        Ok(muted_b),
        Ok(white_b),
        Ok(accent_b),
        Ok(sel_bg),
        Ok(search_fmt),
        Ok(head_fmt),
        Ok(tile_fmt),
        Ok(glyph_fmt),
    ) = (
        canvas.solid_brush(tr, tg, tb, 0.96),
        canvas.solid_brush(mr, mg, mb, 0.82),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.98),
        canvas.solid_brush(ar, ag, ab, 0.96),
        canvas.solid_brush(ar, ag, ab, if is_dark { 0.28 } else { 0.16 }),
        canvas.text_format(
            w!("Segoe UI Variable Display"),
            s(17.5, dpi),
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(12.0, dpi),
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(11.0, dpi),
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Display"),
            s(18.0, dpi),
            DWRITE_FONT_WEIGHT_BOLD,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
    ) {
        // Magnifying glass icon inside search pill
        let mx = layout.pill.left + s(24.0, dpi);
        let my = (layout.pill.top + layout.pill.bottom) * 0.5 - s(1.0, dpi);
        unsafe {
            canvas.rt.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: mx, y: my },
                    radiusX: s(6.5, dpi),
                    radiusY: s(6.5, dpi),
                },
                &muted_b,
                1.9 * dpi,
                None,
            );
            canvas.rt.DrawLine(
                D2D_POINT_2F {
                    x: mx + s(4.8, dpi),
                    y: my + s(4.8, dpi),
                },
                D2D_POINT_2F {
                    x: mx + s(9.5, dpi),
                    y: my + s(9.5, dpi),
                },
                &muted_b,
                2.0 * dpi,
                None,
            );
        }

        // Caret + Query or placeholder
        let text_rc = D2D_RECT_F {
            left: layout.pill.left + s(44.0, dpi),
            top: layout.pill.top,
            right: layout.pill.right - s(18.0, dpi),
            bottom: layout.pill.bottom,
        };
        if st.query.is_empty() {
            let ph = match st.mode {
                SpotMode::Apps => "Applications",
                SpotMode::Files => "Files & Folders",
                SpotMode::Glass => "Liquid Glass Controls",
                SpotMode::System => "System Actions",
                SpotMode::All => "Spotlight Search",
            };
            canvas.draw_text(ph, &search_fmt, text_rc, &muted_b);
            unsafe {
                canvas.rt.DrawLine(
                    D2D_POINT_2F {
                        x: text_rc.left - s(1.0, dpi),
                        y: layout.pill.top + s(14.0, dpi),
                    },
                    D2D_POINT_2F {
                        x: text_rc.left - s(1.0, dpi),
                        y: layout.pill.bottom - s(14.0, dpi),
                    },
                    &accent_b,
                    1.8 * dpi,
                    None,
                );
            }
        } else {
            let disp = format!("{}|", st.query);
            canvas.draw_text(&disp, &search_fmt, text_rc, &text_b);
        }

        // 2. Four Floating Circular Liquid Glass Mode Orbs (`t_395.0s.png`) with crisp vector SF-style glyphs
        let orb_modes = [
            SpotMode::Apps,
            SpotMode::Files,
            SpotMode::Glass,
            SpotMode::System,
        ];
        for (i, (m, orb_rc)) in orb_modes.iter().zip(layout.orbs.iter()).enumerate() {
            let r = (orb_rc.right - orb_rc.left) * 0.5;
            let active = st.mode == *m;
            let hovered = st.hover_orb == i as i32;
            canvas.draw_tahoe_liquid_glass(
                *orb_rc,
                r,
                &st.config,
                bmp_opt.as_ref().map(|b| (b, full_rc)),
                if hovered { glass_boost * 1.12 } else { glass_boost },
                true,
                dpi,
            );
            if active {
                unsafe {
                    canvas.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: *orb_rc,
                            radiusX: r,
                            radiusY: r,
                        },
                        &accent_b,
                    );
                }
            }
            let fg = if active { &white_b } else { &text_b };
            let cx = (orb_rc.left + orb_rc.right) * 0.5;
            let cy = (orb_rc.top + orb_rc.bottom) * 0.5;
            let stroke = 1.65 * dpi;
            unsafe {
                match *m {
                    SpotMode::Apps => {
                        // Crisp 2x2 rounded-square Applications grid glyph
                        let b = s(5.6, dpi);
                        let g = s(2.4, dpi);
                        let rr_r = s(1.6, dpi);
                        for (dx, dy) in [(-b - g * 0.5, -b - g * 0.5), (g * 0.5, -b - g * 0.5), (-b - g * 0.5, g * 0.5), (g * 0.5, g * 0.5)] {
                            canvas.rt.DrawRoundedRectangle(
                                &D2D1_ROUNDED_RECT {
                                    rect: D2D_RECT_F {
                                        left: cx + dx,
                                        top: cy + dy,
                                        right: cx + dx + b,
                                        bottom: cy + dy + b,
                                    },
                                    radiusX: rr_r,
                                    radiusY: rr_r,
                                },
                                fg,
                                stroke,
                                None,
                            );
                        }
                    }
                    SpotMode::Files => {
                        // Crisp macOS Folder glyph
                        let fw = s(8.2, dpi);
                        let fh = s(6.2, dpi);
                        canvas.rt.DrawRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: D2D_RECT_F {
                                    left: cx - fw,
                                    top: cy - fh + s(2.0, dpi),
                                    right: cx + fw,
                                    bottom: cy + fh,
                                },
                                radiusX: s(2.4, dpi),
                                radiusY: s(2.4, dpi),
                            },
                            fg,
                            stroke,
                            None,
                        );
                        canvas.rt.DrawLine(
                            D2D_POINT_2F { x: cx - fw + s(1.2, dpi), y: cy - fh + s(1.8, dpi) },
                            D2D_POINT_2F { x: cx - s(1.5, dpi), y: cy - fh - s(0.8, dpi) },
                            fg,
                            stroke,
                            None,
                        );
                        canvas.rt.DrawLine(
                            D2D_POINT_2F { x: cx - s(1.5, dpi), y: cy - fh - s(0.8, dpi) },
                            D2D_POINT_2F { x: cx + s(2.0, dpi), y: cy - fh + s(1.8, dpi) },
                            fg,
                            stroke,
                            None,
                        );
                    }
                    SpotMode::Glass => {
                        // Crisp 3-layer Liquid Glass stack icon
                        let hw = s(7.6, dpi);
                        let hh = s(3.2, dpi);
                        for (j, dy) in [-s(3.8, dpi), 0.0, s(3.8, dpi)].iter().enumerate() {
                            if j == 0 {
                                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: cy + dy - hh }, D2D_POINT_2F { x: cx + hw, y: cy + dy }, fg, stroke, None);
                                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + hw, y: cy + dy }, D2D_POINT_2F { x: cx, y: cy + dy + hh }, fg, stroke, None);
                                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: cy + dy + hh }, D2D_POINT_2F { x: cx - hw, y: cy + dy }, fg, stroke, None);
                                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - hw, y: cy + dy }, D2D_POINT_2F { x: cx, y: cy + dy - hh }, fg, stroke, None);
                            } else {
                                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - hw, y: cy + dy }, D2D_POINT_2F { x: cx, y: cy + dy + hh }, fg, stroke, None);
                                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: cy + dy + hh }, D2D_POINT_2F { x: cx + hw, y: cy + dy }, fg, stroke, None);
                            }
                        }
                    }
                    _ => {
                        // Crisp macOS Settings dual-slider glyph
                        let hw = s(7.2, dpi);
                        for (yoff, kx) in [(-s(3.6, dpi), cx + s(2.5, dpi)), (s(3.6, dpi), cx - s(2.5, dpi))] {
                            canvas.rt.DrawLine(
                                D2D_POINT_2F { x: cx - hw, y: cy + yoff },
                                D2D_POINT_2F { x: cx + hw, y: cy + yoff },
                                fg,
                                stroke,
                                None,
                            );
                            canvas.rt.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: D2D_POINT_2F { x: kx, y: cy + yoff },
                                    radiusX: s(2.6, dpi),
                                    radiusY: s(2.6, dpi),
                                },
                                fg,
                            );
                        }
                    }
                }
            }
        }

        // 3. Expanded Applications / Results Liquid Glass Card (`frame_02_38.2s.png`)
        if show_panel {
            canvas.draw_tahoe_liquid_glass(
                layout.panel,
                s(22.0, dpi),
                &st.config,
                bmp_opt.as_ref().map(|b| (b, full_rc)),
                glass_boost,
                true,
                dpi,
            );
            let section_title = match st.mode {
                SpotMode::Apps => "Applications",
                SpotMode::Files => "Quick Folders",
                SpotMode::Glass => "Tahoe Liquid Glass",
                SpotMode::System => "System & Settings",
                SpotMode::All => "Top Hits & Applications",
            };
            canvas.draw_text(
                section_title,
                &head_fmt,
                D2D_RECT_F {
                    left: layout.panel.left + s(20.0, dpi),
                    top: layout.panel.top + s(10.0, dpi),
                    right: layout.panel.right - s(20.0, dpi),
                    bottom: layout.panel.top + s(32.0, dpi),
                },
                &muted_b,
            );

            for (i, (entry, r)) in entries.iter().zip(layout.item_rects.iter()).enumerate() {
                let is_sel = i == st.selected_idx || st.hover_item == i as i32;
                if is_sel {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: *r,
                                radiusX: s(14.0, dpi),
                                radiusY: s(14.0, dpi),
                            },
                            &sel_bg,
                        );
                    }
                }

                // Squircle app icon tile
                let ic_sz = s(44.0, dpi);
                let cx = (r.left + r.right) * 0.5;
                let ic_top = r.top + s(8.0, dpi);
                let ic_rc = D2D_RECT_F {
                    left: cx - ic_sz * 0.5,
                    top: ic_top,
                    right: cx + ic_sz * 0.5,
                    bottom: ic_top + ic_sz,
                };
                let (cr, cg, cb) = entry.badge_color;
                if let Ok(bg_b) = canvas.solid_brush(cr, cg, cb, 0.94) {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: ic_rc,
                                radiusX: s(11.0, dpi),
                                radiusY: s(11.0, dpi),
                            },
                            &bg_b,
                        );
                    }
                }
                canvas.draw_text(entry.badge_glyph, &glyph_fmt, ic_rc, &white_b);
                canvas.draw_text(
                    entry.title,
                    &tile_fmt,
                    D2D_RECT_F {
                        left: r.left + s(4.0, dpi),
                        top: ic_rc.bottom + s(4.0, dpi),
                        right: r.right - s(4.0, dpi),
                        bottom: r.bottom - s(2.0, dpi),
                    },
                    &text_b,
                );
            }
        }
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y + slide_y, alpha_u8);
}

fn run_entry(entry: &SpotEntry) {
    match entry.action {
        SpotAction::Shell(target) => {
            let mut wide: Vec<u16> = target.encode_utf16().collect();
            wide.push(0);
            unsafe {
                let _ = ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), None, None, SW_SHOW);
            }
        }
        SpotAction::Host(act, param) => dispatch_host_action(act, param),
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
                let p = (st.anim_start.elapsed().as_secs_f32() / 0.16).clamp(0.0, 1.0);
                render_spotlight(hwnd, st, p);
                if p >= 1.0 {
                    let _ = KillTimer(hwnd, TIMER_SPOT_ANIM);
                }
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE {
                let _ = KillTimer(hwnd, TIMER_SPOT_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_CHAR => {
            let ch = wparam.0 as u32;
            if ch >= 32 && ch < 127 && st.query.len() < 40 {
                if let Some(c) = char::from_u32(ch) {
                    st.query.push(c);
                    st.expanded = true;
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
                st.query.pop();
                st.selected_idx = 0;
                render_spotlight(hwnd, st, 1.0);
            } else if vk == VK_DOWN.0 {
                st.expanded = true;
                let n = filtered_entries(st).len();
                if n > 0 {
                    st.selected_idx = (st.selected_idx + 1) % n;
                }
                render_spotlight(hwnd, st, 1.0);
            } else if vk == VK_UP.0 {
                let n = filtered_entries(st).len();
                if n > 0 {
                    st.selected_idx = if st.selected_idx == 0 { n - 1 } else { st.selected_idx - 1 };
                }
                render_spotlight(hwnd, st, 1.0);
            } else if vk == VK_RETURN.0 {
                let entries = filtered_entries(st);
                if let Some(e) = entries.get(st.selected_idx) {
                    let _ = KillTimer(hwnd, TIMER_SPOT_ANIM);
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    run_entry(e);
                }
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let entries = filtered_entries(st);
            let show_panel = st.expanded || !st.query.is_empty() || st.mode != SpotMode::All;
            let layout = compute_layout(st, entries.len());

            let ho = layout
                .orbs
                .iter()
                .position(|r| hit(r, x, y))
                .map(|i| i as i32)
                .unwrap_or(-1);
            let hi = if show_panel {
                layout
                    .item_rects
                    .iter()
                    .position(|r| hit(r, x, y))
                    .map(|i| i as i32)
                    .unwrap_or(-1)
            } else {
                -1
            };
            if ho != st.hover_orb || hi != st.hover_item {
                st.hover_orb = ho;
                st.hover_item = hi;
                render_spotlight(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let entries = filtered_entries(st);
            let show_panel = st.expanded || !st.query.is_empty() || st.mode != SpotMode::All;
            let layout = compute_layout(st, entries.len());

            let modes = [SpotMode::Apps, SpotMode::Files, SpotMode::Glass, SpotMode::System];
            if let Some(oi) = layout.orbs.iter().position(|r| hit(r, x, y)) {
                let target = modes[oi];
                if st.mode == target && st.expanded {
                    st.mode = SpotMode::All;
                    st.expanded = false;
                } else {
                    st.mode = target;
                    st.expanded = true;
                    st.selected_idx = 0;
                }
                render_spotlight(hwnd, st, 1.0);
                return LRESULT(0);
            }

            if show_panel {
                if let Some(ii) = layout.item_rects.iter().position(|r| hit(r, x, y)) {
                    if let Some(e) = entries.get(ii) {
                        let _ = KillTimer(hwnd, TIMER_SPOT_ANIM);
                        let _ = ShowWindow(hwnd, SW_HIDE);
                        run_entry(e);
                        return LRESULT(0);
                    }
                }
            }

            if !hit(&layout.pill, x, y) && !(show_panel && hit(&layout.panel, x, y)) {
                let _ = KillTimer(hwnd, TIMER_SPOT_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
