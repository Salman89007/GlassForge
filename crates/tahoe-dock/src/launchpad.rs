use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Instant;

use glassforge_common::graphics::{
    capture_blurred_desktop_bgra, convert_bgra_to_clear_glass, convert_bgra_to_dark_icon,
    convert_bgra_to_tinted_glass, GlassCanvas,
};
use glassforge_common::icons::{
    draw_finder_squircle_styled, draw_magnifying_glass, draw_settings_squircle_styled,
    draw_tahoe_icon_squircle_base, draw_terminal_squircle_styled, extract_shell_icon_bgra,
};
use glassforge_common::system::{discover_installed_apps, open_shell_target, InstalledAppEntry};
use glassforge_common::taskbar::get_primary_monitor_info;
use glassforge_common::{GlassConfig, ICON_STYLE_CLEAR, ICON_STYLE_DARK, ICON_STYLE_TINTED};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ELLIPSE, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VK_BACK, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, IsWindowVisible, KillTimer,
    LoadCursorW, RegisterClassW, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE, SW_HIDE,
    SW_SHOW, WA_INACTIVE, WM_ACTIVATE, WM_CHAR, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

const LP_CLASS: PCWSTR = w!("GlassForgeLaunchpadWnd");
const TIMER_LP_ANIM: usize = 721;
static CLASS_REG: OnceLock<()> = OnceLock::new();

// Exact macOS 26 Tahoe Floating Applications Card (`frame_16m05s.png`): 5 columns × 3 rows per page!
const COLS: usize = 5;
const ROWS: usize = 3;
const PER_PAGE: usize = COLS * ROWS;

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

struct LaunchpadState {
    config: GlassConfig,
    dpi: f32,
    screen_x: i32,
    screen_y: i32,
    win_w: i32,
    win_h: i32,
    pad: f32,
    query: String,
    page: usize,
    hover_idx: i32,
    apps: Vec<InstalledAppEntry>,
    icons: HashMap<String, Option<Vec<u8>>>,
    anim_start: Instant,
    backdrop: Option<(u32, u32, Vec<u8>)>,
    canvas: Option<GlassCanvas>,
}

pub struct LaunchpadWindow {
    pub hwnd: HWND,
    state_ptr: *mut LaunchpadState,
}

impl LaunchpadWindow {
    pub fn new(config: GlassConfig, dpi: f32) -> Option<Self> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            CLASS_REG.get_or_init(|| {
                let wc = WNDCLASSW {
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(lp_wnd_proc),
                    hInstance: hinst,
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: LP_CLASS,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
            });

            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                LP_CLASS,
                w!("GlassForge Apps"),
                WS_POPUP,
                0,
                0,
                680,
                540,
                None,
                None,
                hinst,
                None,
            )
            .ok()?;

            let state_ptr = Box::into_raw(Box::new(LaunchpadState {
                config,
                dpi,
                screen_x: 0,
                screen_y: 0,
                win_w: 680,
                win_h: 540,
                pad: s(18.0, dpi),
                query: String::new(),
                page: 0,
                hover_idx: -1,
                apps: Vec::new(),
                icons: HashMap::new(),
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
            st.page = 0;
            st.hover_idx = -1;
            if st.apps.is_empty() {
                st.apps = discover_installed_apps();
            }

            let mon = get_primary_monitor_info();
            let dpi = mon.dpi_scale.clamp(1.0, 2.5);
            st.dpi = dpi;
            let pad = s(18.0, dpi);
            st.pad = pad;

            // Authentic centered floating macOS 26 Tahoe Applications Card (`frame_16m05s.png`)!
            let card_w = s(640.0, dpi).min((mon.width as f32) - s(64.0, dpi));
            let card_h = s(492.0, dpi).min((mon.height as f32) - s(130.0, dpi));
            let win_w = (card_w + pad * 2.0).round() as i32;
            let win_h = (card_h + pad * 2.0).round() as i32;
            let x = mon.full_rect.left + (mon.width - win_w) / 2;
            let y = mon.full_rect.top + ((mon.height - win_h) / 2 - s(14.0, dpi) as i32).max(s(34.0, dpi) as i32);

            st.screen_x = x;
            st.screen_y = y;
            st.win_w = win_w;
            st.win_h = win_h;
            st.backdrop = capture_blurred_desktop_bgra(x, y, win_w, win_h, config.blur_sigma.max(30), 1.18);

            for app in st.apps.iter().take(PER_PAGE) {
                if !st.icons.contains_key(&app.path) {
                    let px = extract_shell_icon_bgra(&app.path, 64);
                    st.icons.insert(app.path.clone(), px);
                }
            }
            st.anim_start = Instant::now();

            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, win_w, win_h, SWP_NOACTIVATE);
            render_apps_card(self.hwnd, st, 0.16);
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            glassforge_common::system::force_foreground_window(self.hwnd);
            let _ = SetTimer(self.hwnd, TIMER_LP_ANIM, 16, None);
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_LP_ANIM);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for LaunchpadWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_invalid() {
                let _ = KillTimer(self.hwnd, TIMER_LP_ANIM);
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

fn filtered_apps(st: &LaunchpadState) -> Vec<InstalledAppEntry> {
    let q = st.query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return st.apps.clone();
    }
    st.apps
        .iter()
        .filter(|a| a.name.to_ascii_lowercase().contains(&q))
        .cloned()
        .collect()
}

struct AppsCardLayout {
    card_rc: D2D_RECT_F,
    search_rc: D2D_RECT_F,
    row_headers: [f32; ROWS],
    tile_rects: Vec<D2D_RECT_F>,
    dot_rects: Vec<D2D_RECT_F>,
}

fn compute_apps_layout(st: &LaunchpadState, page_count: usize, total_pages: usize) -> AppsCardLayout {
    let dpi = st.dpi;
    let wf = st.win_w as f32;
    let hf = st.win_h as f32;
    let pad = st.pad;
    let card_rc = D2D_RECT_F {
        left: pad,
        top: pad,
        right: wf - pad,
        bottom: hf - pad,
    };

    let search_rc = D2D_RECT_F {
        left: card_rc.left + s(18.0, dpi),
        top: card_rc.top + s(12.0, dpi),
        right: card_rc.right - s(18.0, dpi),
        bottom: card_rc.top + s(50.0, dpi),
    };

    let grid_l = card_rc.left + s(20.0, dpi);
    let grid_r = card_rc.right - s(20.0, dpi);
    let grid_w = (grid_r - grid_l).max(200.0);
    let cell_w = grid_w / COLS as f32;

    let body_top = search_rc.bottom + s(12.0, dpi);
    let body_bot = card_rc.bottom - s(34.0, dpi);
    let row_block_h = ((body_bot - body_top) / ROWS as f32).max(s(96.0, dpi));

    let mut row_headers = [0.0f32; ROWS];
    for r in 0..ROWS {
        row_headers[r] = body_top + r as f32 * row_block_h;
    }

    let mut tile_rects = Vec::with_capacity(page_count);
    for i in 0..page_count {
        let r = i / COLS;
        let c = i % COLS;
        let x0 = grid_l + c as f32 * cell_w;
        let y0 = row_headers[r] + s(22.0, dpi);
        let h_cell = (row_block_h - s(28.0, dpi)).max(s(72.0, dpi));
        tile_rects.push(D2D_RECT_F {
            left: x0 + s(4.0, dpi),
            top: y0,
            right: x0 + cell_w - s(4.0, dpi),
            bottom: y0 + h_cell,
        });
    }

    let mut dot_rects = Vec::with_capacity(total_pages);
    if total_pages > 1 {
        let dot_d = s(8.0, dpi);
        let dot_gap = s(9.0, dpi);
        let total_w = total_pages as f32 * dot_d + (total_pages - 1) as f32 * dot_gap;
        let start_x = (wf - total_w) * 0.5;
        let dy = card_rc.bottom - s(22.0, dpi);
        for i in 0..total_pages {
            let x = start_x + i as f32 * (dot_d + dot_gap);
            dot_rects.push(D2D_RECT_F {
                left: x - s(4.0, dpi),
                top: dy - s(4.0, dpi),
                right: x + dot_d + s(4.0, dpi),
                bottom: dy + dot_d + s(4.0, dpi),
            });
        }
    }

    AppsCardLayout {
        card_rc,
        search_rc,
        row_headers,
        tile_rects,
        dot_rects,
    }
}

fn render_apps_card(hwnd: HWND, st: &mut LaunchpadState, anim_p: f32) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi;
    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let slide_y = ((1.0 - ease) * s(12.0, dpi)).round() as i32;
    let alpha_u8 = (ease * 255.0).round().clamp(24.0, 255.0) as u8;

    let all = filtered_apps(st);
    let total_pages = ((all.len() + PER_PAGE - 1) / PER_PAGE).max(1);
    if st.page >= total_pages {
        st.page = total_pages - 1;
    }
    let start = st.page * PER_PAGE;
    let end = (start + PER_PAGE).min(all.len());
    let page_items: Vec<InstalledAppEntry> = all[start..end].to_vec();

    for app in &page_items {
        if !st.icons.contains_key(&app.path) {
            let px = extract_shell_icon_bgra(&app.path, 64);
            st.icons.insert(app.path.clone(), px);
        }
    }

    let lay = compute_apps_layout(st, page_items.len(), total_pages);
    let Some(canvas) = st.canvas.as_mut() else {
        return;
    };
    if !canvas.begin_draw(w, h) {
        return;
    }

    let full_rc = D2D_RECT_F { left: 0.0, top: 0.0, right: wf, bottom: hf };
    let bmp_opt = st
        .backdrop
        .as_ref()
        .and_then(|(bw, bh, px)| canvas.create_bitmap_from_bgra(*bw, *bh, px));

    let is_dark = st.config.effective_is_dark();
    let style = st.config.icon_style;
    let acc_u8 = st.config.accent_rgb();
    let (ar, ag, ab) = st.config.accent_rgb_f(false);

    // Authentic macOS 26 Tahoe Floating Liquid Glass Applications Sheet (`frame_16m05s.png`!)
    canvas.draw_tahoe_liquid_glass(
        lay.card_rc,
        s(26.0, dpi),
        &st.config,
        bmp_opt.as_ref().map(|b| (b, full_rc)),
        if is_dark { 2.25 } else { 2.55 },
        true,
        dpi,
    );

    let (tr, tg, tb) = if is_dark { (0.95, 0.96, 0.99) } else { (0.09, 0.11, 0.15) };
    let (mr, mg, mb) = if is_dark { (0.68, 0.72, 0.80) } else { (0.38, 0.42, 0.48) };

    if let (
        Ok(text_b),
        Ok(muted_b),
        Ok(accent_b),
        Ok(white_b),
        Ok(sep_b),
        Ok(hover_b),
        Ok(search_fmt),
        Ok(sec_fmt),
        Ok(right_fmt),
        Ok(lbl_fmt),
        Ok(glyph_fmt),
    ) = (
        canvas.solid_brush(tr, tg, tb, 0.96),
        canvas.solid_brush(mr, mg, mb, 0.86),
        canvas.solid_brush(ar, ag, ab, 0.96),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.98),
        canvas.solid_brush(tr, tg, tb, if is_dark { 0.16 } else { 0.11 }),
        canvas.solid_brush(tr, tg, tb, if is_dark { 0.16 } else { 0.08 }),
        canvas.text_format(w!("Segoe UI Variable Display"), s(18.5, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Display"), s(11.8, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(11.0, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(11.4, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Display"), s(22.0, dpi), DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
    ) {
        // 1. Top Integrated Search Bar (`[ 🔍 Applications ]` matching `frame_16m05s.png`)
        draw_magnifying_glass(
            canvas,
            lay.search_rc.left + s(13.0, dpi),
            (lay.search_rc.top + lay.search_rc.bottom) * 0.5,
            s(17.0, dpi),
            &text_b,
            1.65 * dpi,
        );
        let stxt_rc = D2D_RECT_F {
            left: lay.search_rc.left + s(32.0, dpi),
            top: lay.search_rc.top,
            right: lay.search_rc.right - s(76.0, dpi),
            bottom: lay.search_rc.bottom,
        };
        if st.query.is_empty() {
            canvas.draw_text("Applications", &search_fmt, stxt_rc, &muted_b);
        } else {
            let qd = format!("{}|", st.query);
            canvas.draw_text(&qd, &search_fmt, stxt_rc, &text_b);
        }
        let page_lbl = format!("{} of {}", st.page + 1, total_pages);
        canvas.draw_text(
            &page_lbl,
            &right_fmt,
            D2D_RECT_F { left: lay.search_rc.right - s(80.0, dpi), top: lay.search_rc.top, right: lay.search_rc.right, bottom: lay.search_rc.bottom },
            &muted_b,
        );

        // Delicate search bar bottom hairline
        unsafe {
            canvas.rt.DrawLine(
                D2D_POINT_2F { x: lay.card_rc.left + s(18.0, dpi), y: lay.search_rc.bottom + s(4.0, dpi) },
                D2D_POINT_2F { x: lay.card_rc.right - s(18.0, dpi), y: lay.search_rc.bottom + s(4.0, dpi) },
                &sep_b,
                1.0,
                None,
            );
        }

        // 2. Categorized Row Headers (`Suggestions`, `Utilities`, `Productivity` matching `frame_16m05s.png`!)
        let row_titles = if st.query.is_empty() && st.page == 0 {
            ["Suggestions", "Utilities", "Productivity"]
        } else if !st.query.is_empty() {
            ["Search Results", "", ""]
        } else {
            ["All Applications", "", ""]
        };
        for r in 0..ROWS {
            let row_start_idx = r * COLS;
            if row_start_idx >= page_items.len() {
                break;
            }
            if !row_titles[r].is_empty() {
                let hy = lay.row_headers[r];
                canvas.draw_text(
                    row_titles[r],
                    &sec_fmt,
                    D2D_RECT_F { left: lay.card_rc.left + s(24.0, dpi), top: hy, right: lay.card_rc.right - s(90.0, dpi), bottom: hy + s(20.0, dpi) },
                    &text_b,
                );
                if st.query.is_empty() && st.page == 0 && total_pages > 1 {
                    canvas.draw_text(
                        "Show More",
                        &right_fmt,
                        D2D_RECT_F { left: lay.card_rc.right - s(100.0, dpi), top: hy, right: lay.card_rc.right - s(24.0, dpi), bottom: hy + s(20.0, dpi) },
                        &accent_b,
                    );
                }
            }
            if r > 0 {
                let sy = lay.row_headers[r] - s(4.0, dpi);
                unsafe {
                    canvas.rt.DrawLine(
                        D2D_POINT_2F { x: lay.card_rc.left + s(22.0, dpi), y: sy },
                        D2D_POINT_2F { x: lay.card_rc.right - s(22.0, dpi), y: sy },
                        &sep_b,
                        0.8,
                        None,
                    );
                }
            }
        }

        // 3. 5×3 Crisp Tahoe 26 Squircle App Grid (`frame_16m05s.png`)
        let base_ic = s(54.0, dpi);
        for (i, (app, cell)) in page_items.iter().zip(lay.tile_rects.iter()).enumerate() {
            let hovered = st.hover_idx == i as i32;
            if hovered {
                unsafe {
                    canvas.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: *cell, radiusX: s(14.0, dpi), radiusY: s(14.0, dpi) },
                        &hover_b,
                    );
                }
            }
            let ic_sz = if hovered { base_ic * 1.07 } else { base_ic };
            let cx = (cell.left + cell.right) * 0.5;
            let ic_top = cell.top + s(6.0, dpi) - (ic_sz - base_ic) * 0.5;
            let ic_rc = D2D_RECT_F {
                left: cx - ic_sz * 0.5,
                top: ic_top,
                right: cx + ic_sz * 0.5,
                bottom: ic_top + ic_sz,
            };
            let ic_r = ic_sz * 0.228;
            canvas.draw_soft_shadow(ic_rc, ic_r, dpi, if hovered { 0.85 } else { 0.50 });

            if app.name == "Finder" {
                draw_finder_squircle_styled(canvas, ic_rc, ic_r, dpi, style, acc_u8, is_dark);
            } else if app.name == "System Settings" {
                draw_settings_squircle_styled(canvas, ic_rc, ic_r, dpi, style, acc_u8, is_dark);
            } else if app.name == "Terminal" || app.name == "Command Prompt" {
                draw_terminal_squircle_styled(canvas, ic_rc, ic_r, dpi, style, acc_u8, is_dark);
            } else if let Some(Some(raw_bgra)) = st.icons.get(&app.path) {
                draw_tahoe_icon_squircle_base(canvas, ic_rc, ic_r, style, acc_u8, is_dark, hovered);
                let processed = match style {
                    ICON_STYLE_DARK => convert_bgra_to_dark_icon(raw_bgra),
                    ICON_STYLE_CLEAR => convert_bgra_to_clear_glass(raw_bgra, is_dark),
                    ICON_STYLE_TINTED => convert_bgra_to_tinted_glass(raw_bgra, acc_u8, is_dark),
                    _ => raw_bgra.clone(),
                };
                if let Some(bmp) = canvas.create_bitmap_from_bgra(64, 64, &processed) {
                    let p = ic_sz * 0.13;
                    let dst = D2D_RECT_F { left: ic_rc.left + p, top: ic_rc.top + p, right: ic_rc.right - p, bottom: ic_rc.bottom - p };
                    unsafe {
                        canvas.rt.DrawBitmap(&bmp, Some(&dst), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                    }
                }
            } else {
                draw_tahoe_icon_squircle_base(canvas, ic_rc, ic_r, style, acc_u8, is_dark, hovered);
                let initial = app.name.chars().next().unwrap_or('A').to_uppercase().to_string();
                canvas.draw_text(&initial, &glyph_fmt, ic_rc, &white_b);
            }

            let disp_name = if app.name.chars().count() > 15 {
                let mut t: String = app.name.chars().take(14).collect();
                t.push('…');
                t
            } else {
                app.name.clone()
            };
            canvas.draw_text(
                &disp_name,
                &lbl_fmt,
                D2D_RECT_F {
                    left: cell.left + s(2.0, dpi),
                    top: cell.top + s(7.0, dpi) + base_ic + s(2.0, dpi),
                    right: cell.right - s(2.0, dpi),
                    bottom: cell.bottom,
                },
                &text_b,
            );
        }

        // 4. Pagination Dots at Bottom of Floating Card
        for (i, drc) in lay.dot_rects.iter().enumerate() {
            let cx = (drc.left + drc.right) * 0.5;
            let cy = (drc.top + drc.bottom) * 0.5;
            let active = i == st.page;
            unsafe {
                canvas.rt.FillEllipse(
                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: s(3.6, dpi), radiusY: s(3.6, dpi) },
                    if active { &accent_b } else { &sep_b },
                );
            }
        }
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y + slide_y, alpha_u8);
}

fn hit(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

unsafe extern "system" fn lp_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut LaunchpadState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_LP_ANIM {
                let p = (st.anim_start.elapsed().as_secs_f32() / 0.16).clamp(0.0, 1.0);
                render_apps_card(hwnd, st, p);
                if p >= 1.0 {
                    let _ = KillTimer(hwnd, TIMER_LP_ANIM);
                }
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE
                && st.anim_start.elapsed().as_millis() > 260
            {
                let _ = KillTimer(hwnd, TIMER_LP_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_CHAR => {
            let ch = wparam.0 as u32;
            if ch >= 32 && ch < 127 && st.query.len() < 36 {
                if let Some(c) = char::from_u32(ch) {
                    st.query.push(c);
                    st.page = 0;
                    st.hover_idx = -1;
                    render_apps_card(hwnd, st, 1.0);
                }
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            if vk == VK_ESCAPE.0 {
                let _ = KillTimer(hwnd, TIMER_LP_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            } else if vk == VK_BACK.0 {
                st.query.pop();
                st.page = 0;
                render_apps_card(hwnd, st, 1.0);
            } else if vk == VK_RIGHT.0 {
                let total_pages = ((filtered_apps(st).len() + PER_PAGE - 1) / PER_PAGE).max(1);
                if st.page + 1 < total_pages {
                    st.page += 1;
                    render_apps_card(hwnd, st, 1.0);
                }
            } else if vk == VK_LEFT.0 {
                if st.page > 0 {
                    st.page -= 1;
                    render_apps_card(hwnd, st, 1.0);
                }
            } else if vk == VK_RETURN.0 {
                let all = filtered_apps(st);
                let start = st.page * PER_PAGE;
                if let Some(app) = all.get(start) {
                    let p = app.path.clone();
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    open_shell_target(&p);
                }
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as i16;
            let total_pages = ((filtered_apps(st).len() + PER_PAGE - 1) / PER_PAGE).max(1);
            if delta < 0 && st.page + 1 < total_pages {
                st.page += 1;
                render_apps_card(hwnd, st, 1.0);
            } else if delta > 0 && st.page > 0 {
                st.page -= 1;
                render_apps_card(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let all = filtered_apps(st);
            let total_pages = ((all.len() + PER_PAGE - 1) / PER_PAGE).max(1);
            let start = st.page * PER_PAGE;
            let count = (all.len().saturating_sub(start)).min(PER_PAGE);
            let lay = compute_apps_layout(st, count, total_pages);
            let hz = lay.tile_rects.iter().position(|r| hit(r, x, y)).map(|i| i as i32).unwrap_or(-1);
            if hz != st.hover_idx {
                st.hover_idx = hz;
                render_apps_card(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let all = filtered_apps(st);
            let total_pages = ((all.len() + PER_PAGE - 1) / PER_PAGE).max(1);
            let start = st.page * PER_PAGE;
            let count = (all.len().saturating_sub(start)).min(PER_PAGE);
            let lay = compute_apps_layout(st, count, total_pages);

            if hit(&lay.search_rc, x, y) {
                return LRESULT(0);
            }
            if let Some(di) = lay.dot_rects.iter().position(|r| hit(r, x, y)) {
                st.page = di;
                render_apps_card(hwnd, st, 1.0);
                return LRESULT(0);
            }
            if let Some(ti) = lay.tile_rects.iter().position(|r| hit(r, x, y)) {
                if let Some(app) = all.get(start + ti) {
                    let p = app.path.clone();
                    let _ = KillTimer(hwnd, TIMER_LP_ANIM);
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    open_shell_target(&p);
                    return LRESULT(0);
                }
            }
            if !hit(&lay.card_rc, x, y) {
                let _ = KillTimer(hwnd, TIMER_LP_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            } else if total_pages > 1 && x > lay.card_rc.right - s(110.0, st.dpi) {
                // Clicking "Show More" advances page cleanly!
                st.page = (st.page + 1) % total_pages;
                render_apps_card(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
