use std::sync::OnceLock;
use std::time::Instant;

use glassforge_common::graphics::{capture_blurred_desktop_bgra, GlassCanvas};
use glassforge_common::system::{empty_recycle_bin, open_shell_target};
use glassforge_common::taskbar::get_primary_monitor_info;
use glassforge_common::{
    GlassConfig, DOCK_POS_BOTTOM, DOCK_POS_LEFT, DOCK_POS_RIGHT, HOST_ACTION_OPEN_LAUNCHPAD,
    HOST_ACTION_OPEN_MISSION_CONTROL, HOST_ACTION_OPEN_STUDIO, HOST_ACTION_QUIT_APP,
    HOST_ACTION_RESTORE_SHELL, HOST_ACTION_SET_DOCK_POSITION, HOST_ACTION_SET_ICON_STYLE,
    HOST_ACTION_SET_STACK_VIEW, HOST_ACTION_TOGGLE_DOCK_AUTOHIDE, ICON_STYLE_CLEAR,
    ICON_STYLE_DARK, ICON_STYLE_DEFAULT, ICON_STYLE_TINTED, STACK_VIEW_FAN, STACK_VIEW_GRID,
    STACK_VIEW_LIST,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, KillTimer, LoadCursorW,
    RegisterClassW, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE, SW_HIDE,
    SW_SHOW, WA_INACTIVE, WM_ACTIVATE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_TIMER,
    WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::apps::{activate_or_launch_animated, close_item_window, DockItem, DockItemKind};
use crate::dispatch_host_action;

const DOCK_MENU_CLASS: PCWSTR = w!("GlassForgeDockMenuWnd");
const TIMER_DM_ANIM: usize = 731;
static CLASS_REG: OnceLock<()> = OnceLock::new();

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

#[derive(Clone)]
struct MenuRow {
    id: u32,
    label: String,
    checked: bool,
    sep_after: bool,
    danger: bool,
}

struct DockMenuState {
    config: GlassConfig,
    dpi: f32,
    items: Vec<MenuRow>,
    target_item: Option<DockItem>,
    target_center: (i32, i32),
    hover_idx: i32,
    screen_x: i32,
    screen_y: i32,
    win_w: i32,
    win_h: i32,
    pad: f32,
    anim_start: Instant,
    backdrop: Option<(u32, u32, Vec<u8>)>,
    canvas: Option<GlassCanvas>,
}

pub struct DockGlassMenu {
    pub hwnd: HWND,
    state_ptr: *mut DockMenuState,
}

impl DockGlassMenu {
    pub fn new(config: GlassConfig, dpi: f32) -> Option<Self> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            CLASS_REG.get_or_init(|| {
                let wc = WNDCLASSW {
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(dm_wnd_proc),
                    hInstance: hinst,
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: DOCK_MENU_CLASS,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
            });

            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                DOCK_MENU_CLASS,
                w!("Dock Context Menu"),
                WS_POPUP,
                0,
                0,
                240,
                260,
                None,
                None,
                hinst,
                None,
            )
            .ok()?;

            let state_ptr = Box::into_raw(Box::new(DockMenuState {
                config,
                dpi,
                items: Vec::new(),
                target_item: None,
                target_center: (0, 0),
                hover_idx: -1,
                screen_x: 0,
                screen_y: 0,
                win_w: 240,
                win_h: 260,
                pad: s(12.0, dpi),
                anim_start: Instant::now(),
                backdrop: None,
                canvas: GlassCanvas::new().ok(),
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            Some(Self { hwnd, state_ptr })
        }
    }

    pub fn show(
        &self,
        config: GlassConfig,
        item: Option<DockItem>,
        center: (i32, i32),
        anchor_x: i32,
        anchor_y: i32,
    ) {
        unsafe {
            let st = &mut *self.state_ptr;
            st.config = config;
            st.target_item = item.clone();
            st.target_center = center;
            st.hover_idx = -1;

            let mut rows = Vec::<MenuRow>::new();
            match item.as_ref().map(|i| i.kind) {
                Some(DockItemKind::DownloadsStack) => {
                    // Exact match to macOS Downloads Folder right-click menu (`02:20`)!
                    rows.push(MenuRow { id: 40, label: "View content as Fan".into(), checked: config.downloads_stack_view == STACK_VIEW_FAN, sep_after: false, danger: false });
                    rows.push(MenuRow { id: 41, label: "View content as Grid".into(), checked: config.downloads_stack_view == STACK_VIEW_GRID, sep_after: false, danger: false });
                    rows.push(MenuRow { id: 42, label: "View content as List".into(), checked: config.downloads_stack_view == STACK_VIEW_LIST, sep_after: true, danger: false });
                    rows.push(MenuRow { id: 43, label: "Open \"Downloads\"".into(), checked: false, sep_after: true, danger: false });
                }
                Some(DockItemKind::Trash) => {
                    rows.push(MenuRow { id: 44, label: "Open Trash".into(), checked: false, sep_after: false, danger: false });
                    rows.push(MenuRow { id: 45, label: "Empty Trash…".into(), checked: false, sep_after: true, danger: true });
                }
                Some(DockItemKind::Launchpad) => {
                    rows.push(MenuRow { id: 46, label: "Open Apps".into(), checked: false, sep_after: false, danger: false });
                    rows.push(MenuRow { id: 47, label: "Mission Control".into(), checked: false, sep_after: true, danger: false });
                }
                _ => {
                    if let Some(it) = &item {
                        rows.push(MenuRow { id: 1, label: format!("Open {}", it.label), checked: false, sep_after: false, danger: false });
                        if it.hwnd.is_some() {
                            rows.push(MenuRow { id: 2, label: format!("Quit {}", it.label), checked: false, sep_after: true, danger: false });
                        } else {
                            if let Some(last) = rows.last_mut() {
                                last.sep_after = true;
                            }
                        }
                    }
                }
            }

            rows.push(MenuRow { id: 10, label: "Icons: Default".into(), checked: config.icon_style == ICON_STYLE_DEFAULT, sep_after: false, danger: false });
            rows.push(MenuRow { id: 11, label: "Icons: Dark".into(), checked: config.icon_style == ICON_STYLE_DARK, sep_after: false, danger: false });
            rows.push(MenuRow { id: 12, label: "Icons: Clear Glass".into(), checked: config.icon_style == ICON_STYLE_CLEAR, sep_after: false, danger: false });
            rows.push(MenuRow { id: 13, label: "Icons: Tinted".into(), checked: config.icon_style == ICON_STYLE_TINTED, sep_after: true, danger: false });
            rows.push(MenuRow { id: 14, label: "Automatically Hide Dock".into(), checked: config.dock_autohide != 0, sep_after: false, danger: false });
            rows.push(MenuRow { id: 15, label: "Position: Bottom".into(), checked: config.dock_position == DOCK_POS_BOTTOM, sep_after: false, danger: false });
            rows.push(MenuRow { id: 16, label: "Position: Left".into(), checked: config.dock_position == DOCK_POS_LEFT, sep_after: false, danger: false });
            rows.push(MenuRow { id: 17, label: "Position: Right".into(), checked: config.dock_position == DOCK_POS_RIGHT, sep_after: true, danger: false });
            rows.push(MenuRow { id: 19, label: "Dock & GlassForge Settings…".into(), checked: false, sep_after: false, danger: false });
            rows.push(MenuRow { id: 20, label: "Restore Windows 11 Taskbar".into(), checked: false, sep_after: false, danger: false });
            rows.push(MenuRow { id: 21, label: "Quit GlassForge".into(), checked: false, sep_after: false, danger: true });

            st.items = rows;
            let mon = get_primary_monitor_info();
            let dpi = mon.dpi_scale.clamp(1.0, 2.5);
            st.dpi = dpi;
            let pad = s(12.0, dpi);
            st.pad = pad;

            let card_w = s(238.0, dpi);
            let row_h = s(24.0, dpi);
            let sep_h = s(9.0, dpi);
            let mut body_h = s(10.0, dpi);
            for r in &st.items {
                body_h += row_h;
                if r.sep_after {
                    body_h += sep_h;
                }
            }
            let win_w = (card_w + pad * 2.0).round() as i32;
            let win_h = (body_h + pad * 2.0).round() as i32;
            let x = (anchor_x - win_w / 2).clamp(mon.full_rect.left + 4, (mon.full_rect.right - win_w - 4).max(4));
            let y = (anchor_y - win_h + pad as i32 - s(8.0, dpi) as i32)
                .clamp(mon.full_rect.top + s(32.0, dpi) as i32, (mon.full_rect.bottom - win_h - 4).max(4));

            st.screen_x = x;
            st.screen_y = y;
            st.win_w = win_w;
            st.win_h = win_h;
            st.backdrop = capture_blurred_desktop_bgra(x, y, win_w, win_h, config.blur_sigma.max(24), 1.15);
            st.anim_start = Instant::now();

            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, win_w, win_h, SWP_NOACTIVATE);
            render_dm(self.hwnd, st, 0.12);
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            glassforge_common::system::force_foreground_window(self.hwnd);
            let _ = SetTimer(self.hwnd, TIMER_DM_ANIM, 16, None);
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_DM_ANIM);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for DockGlassMenu {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_invalid() {
                let _ = KillTimer(self.hwnd, TIMER_DM_ANIM);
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

fn row_rects(st: &DockMenuState) -> Vec<D2D_RECT_F> {
    let dpi = st.dpi;
    let pad = st.pad;
    let row_h = s(24.0, dpi);
    let sep_h = s(9.0, dpi);
    let mut y = pad + s(5.0, dpi);
    let mut out = Vec::with_capacity(st.items.len());
    for it in &st.items {
        out.push(D2D_RECT_F {
            left: pad + s(5.0, dpi),
            top: y,
            right: st.win_w as f32 - pad - s(5.0, dpi),
            bottom: y + row_h,
        });
        y += row_h;
        if it.sep_after {
            y += sep_h;
        }
    }
    out
}

fn render_dm(hwnd: HWND, st: &mut DockMenuState, anim_p: f32) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi;
    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let slide_y = ((1.0 - ease) * s(6.0, dpi)).round() as i32;
    let alpha_u8 = (ease * 255.0).round().clamp(18.0, 255.0) as u8;

    let rects = row_rects(st);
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
    let card_rc = D2D_RECT_F { left: st.pad, top: st.pad, right: wf - st.pad, bottom: hf - st.pad };
    let is_dark = st.config.effective_is_dark();

    canvas.draw_tahoe_liquid_glass(
        card_rc,
        s(14.0, dpi),
        &st.config,
        bmp_opt.as_ref().map(|b| (b, full_rc)),
        if is_dark { 2.25 } else { 2.70 },
        true,
        dpi,
    );

    let (tr, tg, tb) = if is_dark { (0.95, 0.96, 0.98) } else { (0.09, 0.10, 0.13) };
    let (ar, ag, ab) = st.config.accent_rgb_f(false);

    if let (Ok(text_b), Ok(white_b), Ok(accent_b), Ok(danger_b), Ok(sep_b), Ok(fmt)) = (
        canvas.solid_brush(tr, tg, tb, 0.96),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.98),
        canvas.solid_brush(ar, ag, ab, 0.96),
        canvas.solid_brush(0.88, 0.19, 0.22, 0.96),
        canvas.solid_brush(tr, tg, tb, if is_dark { 0.16 } else { 0.12 }),
        canvas.text_format(w!("Segoe UI Variable Text"), s(12.0, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
    ) {
        for (i, (row, rc)) in st.items.iter().zip(rects.iter()).enumerate() {
            let hovered = st.hover_idx == i as i32;
            if hovered {
                unsafe {
                    canvas.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: *rc, radiusX: s(8.0, dpi), radiusY: s(8.0, dpi) },
                        if row.danger { &danger_b } else { &accent_b },
                    );
                }
            }
            let fg = if hovered { &white_b } else if row.danger { &danger_b } else { &text_b };
            if row.checked {
                let cx = rc.left + s(11.0, dpi);
                let cy = (rc.top + rc.bottom) * 0.5;
                unsafe {
                    canvas.rt.DrawLine(D2D_POINT_2F { x: cx - s(3.0, dpi), y: cy }, D2D_POINT_2F { x: cx - s(0.6, dpi), y: cy + s(2.5, dpi) }, fg, 1.5 * dpi, None);
                    canvas.rt.DrawLine(D2D_POINT_2F { x: cx - s(0.6, dpi), y: cy + s(2.5, dpi) }, D2D_POINT_2F { x: cx + s(3.6, dpi), y: cy - s(2.6, dpi) }, fg, 1.5 * dpi, None);
                }
            }
            canvas.draw_text(
                &row.label,
                &fmt,
                D2D_RECT_F { left: rc.left + s(22.0, dpi), top: rc.top, right: rc.right - s(8.0, dpi), bottom: rc.bottom },
                fg,
            );
            if row.sep_after {
                let sy = rc.bottom + s(4.5, dpi);
                unsafe {
                    canvas.rt.DrawLine(D2D_POINT_2F { x: card_rc.left + s(12.0, dpi), y: sy }, D2D_POINT_2F { x: card_rc.right - s(12.0, dpi), y: sy }, &sep_b, 1.0, None);
                }
            }
        }
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y + slide_y, alpha_u8);
}

fn hit(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

unsafe extern "system" fn dm_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DockMenuState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_DM_ANIM {
                let p = (st.anim_start.elapsed().as_secs_f32() / 0.13).clamp(0.0, 1.0);
                render_dm(hwnd, st, p);
                if p >= 1.0 {
                    let _ = KillTimer(hwnd, TIMER_DM_ANIM);
                }
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE && st.anim_start.elapsed().as_millis() > 260 {
                let _ = KillTimer(hwnd, TIMER_DM_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 as u16 == VK_ESCAPE.0 {
                let _ = KillTimer(hwnd, TIMER_DM_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let rects = row_rects(st);
            let hz = rects.iter().position(|r| hit(r, x, y)).map(|i| i as i32).unwrap_or(-1);
            if hz != st.hover_idx {
                st.hover_idx = hz;
                render_dm(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let rects = row_rects(st);
            if let Some(i) = rects.iter().position(|r| hit(r, x, y)) {
                let cmd = st.items[i].id;
                let item = st.target_item.clone();
                let (tx, ty) = st.target_center;
                let cfg = st.config;
                let _ = KillTimer(hwnd, TIMER_DM_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
                match cmd {
                    1 => {
                        if let Some(it) = item {
                            if it.kind == DockItemKind::GlassForgeStudio {
                                dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0);
                            } else {
                                activate_or_launch_animated(&it, tx, ty, cfg);
                            }
                        }
                    }
                    2 => {
                        if let Some(it) = item {
                            close_item_window(&it);
                        }
                    }
                    10 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_DEFAULT),
                    11 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_DARK),
                    12 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_CLEAR),
                    13 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_TINTED),
                    14 => dispatch_host_action(HOST_ACTION_TOGGLE_DOCK_AUTOHIDE, 0),
                    15 => dispatch_host_action(HOST_ACTION_SET_DOCK_POSITION, DOCK_POS_BOTTOM),
                    16 => dispatch_host_action(HOST_ACTION_SET_DOCK_POSITION, DOCK_POS_LEFT),
                    17 => dispatch_host_action(HOST_ACTION_SET_DOCK_POSITION, DOCK_POS_RIGHT),
                    19 => dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0),
                    20 => dispatch_host_action(HOST_ACTION_RESTORE_SHELL, 0),
                    21 => dispatch_host_action(HOST_ACTION_QUIT_APP, 0),
                    40 => dispatch_host_action(HOST_ACTION_SET_STACK_VIEW, STACK_VIEW_FAN),
                    41 => dispatch_host_action(HOST_ACTION_SET_STACK_VIEW, STACK_VIEW_GRID),
                    42 => dispatch_host_action(HOST_ACTION_SET_STACK_VIEW, STACK_VIEW_LIST),
                    43 => open_shell_target("shell:Downloads"),
                    44 => open_shell_target("shell:RecycleBinFolder"),
                    45 => empty_recycle_bin(),
                    46 => dispatch_host_action(HOST_ACTION_OPEN_LAUNCHPAD, 0),
                    47 => dispatch_host_action(HOST_ACTION_OPEN_MISSION_CONTROL, 0),
                    _ => {}
                }
            } else {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
