use std::sync::OnceLock;
use std::time::Instant;

use glassforge_common::graphics::{capture_blurred_desktop_bgra, GlassCanvas};
use glassforge_common::{
    GlassConfig, HOST_ACTION_OPEN_SPOTLIGHT, HOST_ACTION_OPEN_STUDIO,
    HOST_ACTION_OPEN_TRAY_MANAGER, HOST_ACTION_QUIT_APP, HOST_ACTION_RESTORE_SHELL,
    HOST_ACTION_SET_ICON_STYLE, HOST_ACTION_SET_PRESET, HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT,
    ICON_STYLE_CLEAR, ICON_STYLE_DARK, ICON_STYLE_DEFAULT, ICON_STYLE_TINTED, PRESET_CLEAR,
    PRESET_MIDNIGHT, PRESET_TINTED,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{D2D1_ELLIPSE, D2D1_ROUNDED_RECT};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, IsWindowVisible, KillTimer,
    LoadCursorW, RegisterClassW, SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE,
    SW_HIDE, SW_SHOW, WA_INACTIVE, WM_ACTIVATE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE,
    WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::dispatch_host_action;

const MENU_POPUP_CLASS: PCWSTR = w!("GlassForgeMenuPopupWnd");
const TIMER_MENU_ANIM: usize = 401;
static CLASS_REG: OnceLock<()> = OnceLock::new();

#[derive(Clone)]
pub struct GlassMenuItem {
    pub id: u32,
    pub label: &'static str,
    pub shortcut: &'static str,
    pub checked: bool,
    pub separator_after: bool,
    pub danger: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PopupKind {
    Menu,
    WifiPopover,
}

struct MenuPopupState {
    config: GlassConfig,
    dpi: f32,
    kind: PopupKind,
    items: Vec<GlassMenuItem>,
    wifi_connected: bool,
    hover_idx: i32,
    screen_x: i32,
    screen_y: i32,
    win_w: i32,
    win_h: i32,
    pad: f32,
    anim_start: Instant,
    animating: bool,
    backdrop: Option<(u32, u32, Vec<u8>)>,
    canvas: Option<GlassCanvas>,
}

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

pub struct GlassMenuPopup {
    pub hwnd: HWND,
    state_ptr: *mut MenuPopupState,
}

impl GlassMenuPopup {
    pub fn new(config: GlassConfig, dpi: f32) -> Option<Self> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            CLASS_REG.get_or_init(|| {
                let wc = WNDCLASSW {
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(menu_popup_wnd_proc),
                    hInstance: hinst,
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: MENU_POPUP_CLASS,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
            });

            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                MENU_POPUP_CLASS,
                w!("GlassForge Liquid Menu"),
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

            let state_ptr = Box::into_raw(Box::new(MenuPopupState {
                config,
                dpi,
                kind: PopupKind::Menu,
                items: Vec::new(),
                wifi_connected: true,
                hover_idx: -1,
                screen_x: 0,
                screen_y: 0,
                win_w: 240,
                win_h: 260,
                pad: s(12.0, dpi),
                anim_start: Instant::now(),
                animating: false,
                backdrop: None,
                canvas: GlassCanvas::new().ok(),
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            Some(Self { hwnd, state_ptr })
        }
    }

    pub fn show_menu(
        &self,
        config: GlassConfig,
        items: Vec<GlassMenuItem>,
        anchor_x: i32,
        anchor_y: i32,
        screen_w: i32,
    ) {
        unsafe {
            let st = &mut *self.state_ptr;
            st.config = config;
            st.kind = PopupKind::Menu;
            st.items = items;
            st.hover_idx = -1;
            let dpi = st.dpi;
            let pad = s(12.0, dpi);
            st.pad = pad;

            let card_w = s(292.0, dpi);
            let row_h = s(27.0, dpi);
            let sep_h = s(9.0, dpi);
            let mut body_h = s(12.0, dpi);
            for it in &st.items {
                body_h += row_h;
                if it.separator_after {
                    body_h += sep_h;
                }
            }
            let win_w = (card_w + pad * 2.0).round() as i32;
            let win_h = (body_h + pad * 2.0).round() as i32;
            let x = (anchor_x - pad as i32).clamp(4, (screen_w - win_w - 4).max(4));
            let y = anchor_y + s(4.0, dpi) as i32 - pad as i32;

            self.open_at(x, y, win_w, win_h);
        }
    }

    pub fn show_wifi_popover(
        &self,
        config: GlassConfig,
        wifi_connected: bool,
        anchor_right_x: i32,
        anchor_y: i32,
        screen_w: i32,
    ) {
        unsafe {
            let st = &mut *self.state_ptr;
            st.config = config;
            st.kind = PopupKind::WifiPopover;
            st.wifi_connected = wifi_connected;
            st.items.clear();
            st.hover_idx = -1;
            let dpi = st.dpi;
            let pad = s(12.0, dpi);
            st.pad = pad;

            let card_w = s(274.0, dpi);
            let card_h = s(192.0, dpi);
            let win_w = (card_w + pad * 2.0).round() as i32;
            let win_h = (card_h + pad * 2.0).round() as i32;
            let x = (anchor_right_x - win_w + pad as i32).clamp(4, (screen_w - win_w - 4).max(4));
            let y = anchor_y + s(4.0, dpi) as i32 - pad as i32;

            self.open_at(x, y, win_w, win_h);
        }
    }

    unsafe fn open_at(&self, x: i32, y: i32, win_w: i32, win_h: i32) {
        let _ = ShowWindow(self.hwnd, SW_HIDE);
        let st = &mut *self.state_ptr;
        st.screen_x = x;
        st.screen_y = y;
        st.win_w = win_w;
        st.win_h = win_h;
        st.backdrop = capture_blurred_desktop_bgra(
            x,
            y,
            win_w,
            win_h,
            st.config.blur_sigma.max(24),
            1.16,
        );
        st.anim_start = Instant::now();
        st.animating = true;

        let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, win_w, win_h, SWP_NOACTIVATE);
        render_popup(self.hwnd, st, 0.08);
        let _ = ShowWindow(self.hwnd, SW_SHOW);
        let _ = SetForegroundWindow(self.hwnd);
        let _ = SetTimer(self.hwnd, TIMER_MENU_ANIM, 16, None);
    }

    pub fn hide(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_MENU_ANIM);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    pub fn is_visible(&self) -> bool {
        unsafe { IsWindowVisible(self.hwnd).as_bool() }
    }
}

impl Drop for GlassMenuPopup {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_invalid() {
                let _ = KillTimer(self.hwnd, TIMER_MENU_ANIM);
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

fn open_shell(target: &str) {
    let mut wide: Vec<u16> = target.encode_utf16().collect();
    wide.push(0);
    unsafe {
        let _ = ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), None, None, SW_SHOW);
    }
}

fn compute_item_rects(st: &MenuPopupState) -> Vec<D2D_RECT_F> {
    let dpi = st.dpi;
    let pad = st.pad;
    let card_l = pad;
    let card_r = st.win_w as f32 - pad;
    let row_h = s(27.0, dpi);
    let sep_h = s(9.0, dpi);
    let mut y = pad + s(6.0, dpi);
    let mut out = Vec::with_capacity(st.items.len());
    for it in &st.items {
        out.push(D2D_RECT_F {
            left: card_l + s(6.0, dpi),
            top: y,
            right: card_r - s(6.0, dpi),
            bottom: y + row_h,
        });
        y += row_h;
        if it.separator_after {
            y += sep_h;
        }
    }
    out
}

fn render_popup(hwnd: HWND, st: &mut MenuPopupState, anim_p: f32) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi;
    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let slide_y = ((1.0 - ease) * -s(8.0, dpi)).round() as i32;
    let alpha_u8 = (ease * 255.0).round().clamp(16.0, 255.0) as u8;

    let item_rects = if st.kind == PopupKind::Menu {
        compute_item_rects(st)
    } else {
        Vec::new()
    };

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
    let card_rc = D2D_RECT_F {
        left: st.pad,
        top: st.pad,
        right: wf - st.pad,
        bottom: hf - st.pad,
    };

    let is_dark = st.config.effective_is_dark();
    let radius = match st.kind {
        PopupKind::WifiPopover => s(20.0, dpi),
        PopupKind::Menu => s(15.0, dpi),
    };
    canvas.draw_tahoe_liquid_glass(
        card_rc,
        radius,
        &st.config,
        bmp_opt.as_ref().map(|b| (b, full_rc)),
        if is_dark { 2.15 } else { 2.55 },
        true,
        dpi,
    );

    let (tr, tg, tb) = if is_dark {
        (0.95, 0.96, 0.98)
    } else {
        (0.09, 0.11, 0.14)
    };
    let (mr, mg, mb) = if is_dark {
        (0.72, 0.76, 0.82)
    } else {
        (0.32, 0.36, 0.42)
    };
    let (ar, ag, ab) = st.config.accent_rgb_f(false);

    if let (
        Ok(text_b),
        Ok(muted_b),
        Ok(white_b),
        Ok(white_dim),
        Ok(accent_b),
        Ok(danger_b),
        Ok(sep_b),
        Ok(lbl_fmt),
        Ok(bold_fmt),
        Ok(sc_fmt),
    ) = (
        canvas.solid_brush(tr, tg, tb, 0.96),
        canvas.solid_brush(mr, mg, mb, 0.84),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.98),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.78),
        canvas.solid_brush(ar, ag, ab, 0.96),
        canvas.solid_brush(0.88, 0.19, 0.22, 0.96),
        canvas.solid_brush(tr, tg, tb, if is_dark { 0.16 } else { 0.12 }),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(12.5, dpi),
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Display"),
            s(13.0, dpi),
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(11.0, dpi),
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_TRAILING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
    ) {
        match st.kind {
            PopupKind::Menu => {
                for (idx, (item, r)) in st.items.iter().zip(item_rects.iter()).enumerate() {
                    let hovered = st.hover_idx == idx as i32;
                    if hovered {
                        let pill = D2D1_ROUNDED_RECT {
                            rect: *r,
                            radiusX: s(8.0, dpi),
                            radiusY: s(8.0, dpi),
                        };
                        unsafe {
                            canvas.rt.FillRoundedRectangle(
                                &pill,
                                if item.danger { &danger_b } else { &accent_b },
                            );
                        }
                    }

                    let fg = if hovered {
                        &white_b
                    } else if item.danger {
                        &danger_b
                    } else {
                        &text_b
                    };
                    let sc = if hovered { &white_dim } else { &muted_b };

                    // Crisp macOS Tahoe 26 leading checkmark on active/selected items
                    let cx = r.left + s(13.0, dpi);
                    let cy = (r.top + r.bottom) * 0.5;
                    if item.checked {
                        unsafe {
                            canvas.rt.DrawLine(
                                D2D_POINT_2F { x: cx - s(3.5, dpi), y: cy },
                                D2D_POINT_2F { x: cx - s(0.8, dpi), y: cy + s(2.8, dpi) },
                                fg,
                                1.65 * dpi,
                                None,
                            );
                            canvas.rt.DrawLine(
                                D2D_POINT_2F { x: cx - s(0.8, dpi), y: cy + s(2.8, dpi) },
                                D2D_POINT_2F { x: cx + s(4.0, dpi), y: cy - s(3.0, dpi) },
                                fg,
                                1.65 * dpi,
                                None,
                            );
                        }
                    }

                    canvas.draw_text(
                        item.label,
                        &lbl_fmt,
                        D2D_RECT_F {
                            left: r.left + s(26.0, dpi),
                            top: r.top,
                            right: r.right - s(10.0, dpi),
                            bottom: r.bottom,
                        },
                        fg,
                    );

                    if !item.shortcut.is_empty() {
                        canvas.draw_text(
                            item.shortcut,
                            &sc_fmt,
                            D2D_RECT_F {
                                left: r.left + s(26.0, dpi),
                                top: r.top,
                                right: r.right - s(10.0, dpi),
                                bottom: r.bottom,
                            },
                            sc,
                        );
                    }

                    if item.separator_after {
                        let sy = r.bottom + s(4.5, dpi);
                        unsafe {
                            canvas.rt.DrawLine(
                                D2D_POINT_2F { x: card_rc.left + s(14.0, dpi), y: sy },
                                D2D_POINT_2F { x: card_rc.right - s(14.0, dpi), y: sy },
                                &sep_b,
                                1.0,
                                None,
                            );
                        }
                    }
                }
            }
            PopupKind::WifiPopover => {
                // Matches macOS Tahoe 26 Wi-Fi Liquid Glass popover (`t_399.0s.png`)
                let l = card_rc.left + s(14.0, dpi);
                let r = card_rc.right - s(14.0, dpi);
                let top = card_rc.top + s(12.0, dpi);

                canvas.draw_text(
                    "Wi-Fi",
                    &bold_fmt,
                    D2D_RECT_F {
                        left: l,
                        top,
                        right: r - s(52.0, dpi),
                        bottom: top + s(24.0, dpi),
                    },
                    &text_b,
                );

                // Tahoe pill toggle switch on right
                let sw_w = s(38.0, dpi);
                let sw_h = s(21.0, dpi);
                let sw_rc = D2D_RECT_F {
                    left: r - sw_w,
                    top: top + s(1.5, dpi),
                    right: r,
                    bottom: top + s(1.5, dpi) + sw_h,
                };
                unsafe {
                    canvas.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: sw_rc,
                            radiusX: sw_h * 0.5,
                            radiusY: sw_h * 0.5,
                        },
                        if st.wifi_connected { &accent_b } else { &sep_b },
                    );
                    let knob_x = if st.wifi_connected {
                        sw_rc.right - sw_h * 0.5
                    } else {
                        sw_rc.left + sw_h * 0.5
                    };
                    canvas.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F {
                                x: knob_x,
                                y: (sw_rc.top + sw_rc.bottom) * 0.5,
                            },
                            radiusX: sw_h * 0.41,
                            radiusY: sw_h * 0.41,
                        },
                        &white_b,
                    );
                }

                // Divider
                let d1 = top + s(32.0, dpi);
                unsafe {
                    canvas.rt.DrawLine(
                        D2D_POINT_2F { x: l, y: d1 },
                        D2D_POINT_2F { x: r, y: d1 },
                        &sep_b,
                        1.0,
                        None,
                    );
                }

                canvas.draw_text(
                    "Known Network",
                    &lbl_fmt,
                    D2D_RECT_F {
                        left: l,
                        top: d1 + s(6.0, dpi),
                        right: r,
                        bottom: d1 + s(24.0, dpi),
                    },
                    &muted_b,
                );

                // Active Network row
                let net_rc = D2D_RECT_F {
                    left: card_rc.left + s(6.0, dpi),
                    top: d1 + s(28.0, dpi),
                    right: card_rc.right - s(6.0, dpi),
                    bottom: d1 + s(64.0, dpi),
                };
                if st.hover_idx == 1 {
                    unsafe {
                        canvas.rt.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: net_rc,
                                radiusX: s(10.0, dpi),
                                radiusY: s(10.0, dpi),
                            },
                            &accent_b,
                        );
                    }
                }
                let cy = (net_rc.top + net_rc.bottom) * 0.5;
                let badge_cx = net_rc.left + s(22.0, dpi);
                unsafe {
                    canvas.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F { x: badge_cx, y: cy },
                            radiusX: s(13.0, dpi),
                            radiusY: s(13.0, dpi),
                        },
                        if st.hover_idx == 1 { &white_b } else { &accent_b },
                    );
                    let wcol = if st.hover_idx == 1 { &accent_b } else { &white_b };
                    let wy = cy + s(4.0, dpi);
                    canvas.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F { x: badge_cx, y: wy },
                            radiusX: s(1.5, dpi),
                            radiusY: s(1.5, dpi),
                        },
                        wcol,
                    );
                    for (i, span) in [(1, 3.8f32), (2, 6.4f32)] {
                        let ya = wy - s(i as f32 * 2.8, dpi);
                        let half = s(span, dpi);
                        canvas.rt.DrawLine(
                            D2D_POINT_2F { x: badge_cx - half, y: ya + s(0.9, dpi) },
                            D2D_POINT_2F { x: badge_cx, y: ya - s(1.0, dpi) },
                            wcol,
                            1.5 * dpi,
                            None,
                        );
                        canvas.rt.DrawLine(
                            D2D_POINT_2F { x: badge_cx, y: ya - s(1.0, dpi) },
                            D2D_POINT_2F { x: badge_cx + half, y: ya + s(0.9, dpi) },
                            wcol,
                            1.5 * dpi,
                            None,
                        );
                    }
                }

                let net_label = if st.wifi_connected {
                    "Wi-Fi 6E · Connected"
                } else {
                    "Not Connected"
                };
                canvas.draw_text(
                    net_label,
                    &bold_fmt,
                    D2D_RECT_F {
                        left: net_rc.left + s(42.0, dpi),
                        top: net_rc.top,
                        right: net_rc.right - s(10.0, dpi),
                        bottom: net_rc.bottom,
                    },
                    if st.hover_idx == 1 { &white_b } else { &text_b },
                );

                // Divider 2
                let d2 = net_rc.bottom + s(8.0, dpi);
                unsafe {
                    canvas.rt.DrawLine(
                        D2D_POINT_2F { x: l, y: d2 },
                        D2D_POINT_2F { x: r, y: d2 },
                        &sep_b,
                        1.0,
                        None,
                    );
                }

                // Other Networks + Wi-Fi Settings...
                let row1 = D2D_RECT_F {
                    left: card_rc.left + s(6.0, dpi),
                    top: d2 + s(5.0, dpi),
                    right: card_rc.right - s(6.0, dpi),
                    bottom: d2 + s(32.0, dpi),
                };
                let row2 = D2D_RECT_F {
                    left: card_rc.left + s(6.0, dpi),
                    top: row1.bottom + s(2.0, dpi),
                    right: card_rc.right - s(6.0, dpi),
                    bottom: row1.bottom + s(29.0, dpi),
                };
                for (zid, rbox, label, right_lbl) in [
                    (2, row1, "Other Networks", "›"),
                    (3, row2, "Wi-Fi Settings…", ""),
                ] {
                    if st.hover_idx == zid {
                        unsafe {
                            canvas.rt.FillRoundedRectangle(
                                &D2D1_ROUNDED_RECT {
                                    rect: rbox,
                                    radiusX: s(8.0, dpi),
                                    radiusY: s(8.0, dpi),
                                },
                                &accent_b,
                            );
                        }
                    }
                    let fg = if st.hover_idx == zid { &white_b } else { &text_b };
                    canvas.draw_text(
                        label,
                        &lbl_fmt,
                        D2D_RECT_F {
                            left: rbox.left + s(10.0, dpi),
                            top: rbox.top,
                            right: rbox.right - s(12.0, dpi),
                            bottom: rbox.bottom,
                        },
                        fg,
                    );
                    if !right_lbl.is_empty() {
                        canvas.draw_text(
                            right_lbl,
                            &sc_fmt,
                            D2D_RECT_F {
                                left: rbox.left + s(10.0, dpi),
                                top: rbox.top,
                                right: rbox.right - s(10.0, dpi),
                                bottom: rbox.bottom,
                            },
                            if st.hover_idx == zid { &white_dim } else { &muted_b },
                        );
                    }
                }
            }
        }
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y + slide_y, alpha_u8);
}

fn execute_menu_cmd(cmd: u32) {
    match cmd {
        1 => dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0),
        2 => dispatch_host_action(HOST_ACTION_OPEN_TRAY_MANAGER, 0),
        3 => dispatch_host_action(HOST_ACTION_OPEN_SPOTLIGHT, 0),
        10 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_CLEAR),
        11 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_TINTED),
        12 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_MIDNIGHT),
        14 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_DEFAULT),
        15 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_DARK),
        16 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_CLEAR),
        17 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_TINTED),
        18 => dispatch_host_action(HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT, 0),
        20 => open_shell("ms-settings:"),
        21 => open_shell("taskmgr.exe"),
        22 => open_shell("ms-settings:network-wifi"),
        23 => open_shell("ms-settings:personalization"),
        24 => open_shell("ms-settings:clipboard"),
        25 => open_shell("explorer.exe"),
        26 => open_shell("wt.exe"),
        27 => open_shell("shell:Downloads"),
        28 => open_shell("shell:Desktop"),
        29 => open_shell("shell:Personal"),
        30 => dispatch_host_action(HOST_ACTION_RESTORE_SHELL, 0),
        31 => dispatch_host_action(HOST_ACTION_QUIT_APP, 0),
        _ => {}
    }
}

fn hit(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

unsafe extern "system" fn menu_popup_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut MenuPopupState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_MENU_ANIM {
                let p = (st.anim_start.elapsed().as_secs_f32() / 0.14).clamp(0.0, 1.0);
                render_popup(hwnd, st, p);
                if p >= 1.0 {
                    st.animating = false;
                    let _ = KillTimer(hwnd, TIMER_MENU_ANIM);
                }
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE {
                let _ = KillTimer(hwnd, TIMER_MENU_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 as u16 == VK_ESCAPE.0 {
                let _ = KillTimer(hwnd, TIMER_MENU_ANIM);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let hz = match st.kind {
                PopupKind::Menu => {
                    let rects = compute_item_rects(st);
                    rects
                        .iter()
                        .position(|r| hit(r, x, y))
                        .map(|i| i as i32)
                        .unwrap_or(-1)
                }
                PopupKind::WifiPopover => {
                    let dpi = st.dpi;
                    let d1 = st.pad + s(44.0, dpi);
                    let net_bot = d1 + s(64.0, dpi);
                    let d2 = net_bot + s(8.0, dpi);
                    if y >= d1 + s(28.0, dpi) && y <= net_bot {
                        1
                    } else if y >= d2 + s(5.0, dpi) && y <= d2 + s(32.0, dpi) {
                        2
                    } else if y > d2 + s(32.0, dpi) && y <= d2 + s(64.0, dpi) {
                        3
                    } else {
                        -1
                    }
                }
            };
            if hz != st.hover_idx {
                st.hover_idx = hz;
                render_popup(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            match st.kind {
                PopupKind::Menu => {
                    let rects = compute_item_rects(st);
                    if let Some(idx) = rects.iter().position(|r| hit(r, x, y)) {
                        let cmd = st.items[idx].id;
                        let _ = KillTimer(hwnd, TIMER_MENU_ANIM);
                        let _ = ShowWindow(hwnd, SW_HIDE);
                        execute_menu_cmd(cmd);
                    }
                }
                PopupKind::WifiPopover => {
                    let _ = KillTimer(hwnd, TIMER_MENU_ANIM);
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    open_shell("ms-settings:network-wifi");
                }
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
