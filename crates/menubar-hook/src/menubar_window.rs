use std::sync::OnceLock;

use glassforge_common::dwm::apply_overlay_acrylic;
use glassforge_common::graphics::GlassCanvas;
use glassforge_common::taskbar::get_primary_monitor_info;
use glassforge_common::{
    GlassConfig, HOST_ACTION_OPEN_STUDIO, HOST_ACTION_QUIT_APP, HOST_ACTION_RESTORE_SHELL,
    HOST_ACTION_SET_PRESET, HOST_ACTION_TOGGLE_CLEAR_ICONS, PRESET_CLEAR, PRESET_MIDNIGHT,
    PRESET_TINTED,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{D2D1_ELLIPSE, D2D1_ROUNDED_RECT};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, InvalidateRect, PAINTSTRUCT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    GetClientRect, GetWindowLongPtrW, KillTimer, LoadCursorW, PostQuitMessage, RegisterClassW,
    SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos, TrackPopupMenu,
    CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, MF_CHECKED, MF_SEPARATOR,
    MF_STRING, SWP_NOACTIVATE, SW_SHOW, TPM_LEFTALIGN, TPM_RETURNCMD, TPM_TOPALIGN, WM_APP,
    WM_DESTROY, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_PAINT, WM_TIMER, WNDCLASSW,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};

use crate::control_center::ControlCenterWindow;
use crate::dispatch_host_action;
use crate::system_info::{query_system_snapshot, SystemSnapshot};

pub const WM_MENUBAR_UPDATE: u32 = WM_APP + 10;
pub const WM_MENUBAR_STOP: u32 = WM_APP + 11;

const MENUBAR_CLASS: PCWSTR = w!("GlassForgeMenuBarWnd");
const TIMER_REFRESH: usize = 101;
static CLASS_REG: OnceLock<()> = OnceLock::new();

pub struct MenuBarState {
    pub config: GlassConfig,
    snapshot: SystemSnapshot,
    dpi_scale: f32,
    screen_w: i32,
    bar_h: i32,
    canvas: Option<GlassCanvas>,
    control_center: Option<ControlCenterWindow>,
    hover_item: i32,
}

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

pub fn run_menubar_loop(
    initial_config: GlassConfig,
    hwnd_tx: std::sync::mpsc::Sender<isize>,
) {
    unsafe {
        let Ok(hmod) = GetModuleHandleW(None) else {
            let _ = hwnd_tx.send(0);
            return;
        };
        let hinst: HINSTANCE = hmod.into();

        CLASS_REG.get_or_init(|| {
            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(menubar_wnd_proc),
                hInstance: hinst,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: MENUBAR_CLASS,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);
        });

        let mon = get_primary_monitor_info();
        let dpi = mon.dpi_scale.clamp(1.0, 2.5);
        let bar_h = s(30.0, dpi) as i32;

        let Ok(hwnd) = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            MENUBAR_CLASS,
            w!("GlassForge Menu Bar"),
            WS_POPUP | WS_VISIBLE,
            mon.full_rect.left,
            mon.full_rect.top,
            mon.width,
            bar_h,
            None,
            None,
            hinst,
            None,
        ) else {
            let _ = hwnd_tx.send(0);
            return;
        };

        let snapshot = query_system_snapshot("Finder");
        let cc = ControlCenterWindow::new(initial_config, snapshot.clone(), dpi);

        let boxed = Box::new(MenuBarState {
            config: initial_config,
            snapshot,
            dpi_scale: dpi,
            screen_w: mon.width,
            bar_h,
            canvas: GlassCanvas::new().ok(),
            control_center: cc,
            hover_item: -1,
        });
        let raw_ptr = Box::into_raw(boxed);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, raw_ptr as isize);

        apply_overlay_acrylic(hwnd, &initial_config, 0.78, false);
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            mon.full_rect.left,
            mon.full_rect.top,
            mon.width,
            bar_h,
            SWP_NOACTIVATE,
        );
        let _ = SetTimer(hwnd, TIMER_REFRESH, 500, None);
        let _ = InvalidateRect(hwnd, None, false);
        let _ = hwnd_tx.send(hwnd.0 as isize);

        let mut msg = windows::Win32::UI::WindowsAndMessaging::MSG::default();
        while windows::Win32::UI::WindowsAndMessaging::GetMessageW(&mut msg, HWND::default(), 0, 0)
            .as_bool()
        {
            let _ = windows::Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
            windows::Win32::UI::WindowsAndMessaging::DispatchMessageW(&msg);
        }

        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        drop(Box::from_raw(raw_ptr));
    }
}

struct BarLayout {
    logo: D2D_RECT_F,
    app_name: D2D_RECT_F,
    menus: [D2D_RECT_F; 4], // File, Edit, View, Window
    wifi: D2D_RECT_F,
    battery: Option<D2D_RECT_F>,
    control_center: D2D_RECT_F,
    clock: D2D_RECT_F,
}

fn compute_layout(st: &MenuBarState, w: f32, h: f32) -> BarLayout {
    let dpi = st.dpi_scale;
    let pad_y = s(3.0, dpi);
    let top = pad_y;
    let bot = h - pad_y;

    let mut x = s(10.0, dpi);
    let logo = D2D_RECT_F {
        left: x,
        top,
        right: x + s(30.0, dpi),
        bottom: bot,
    };
    x = logo.right + s(4.0, dpi);

    let app_w = ((st.snapshot.active_app.len() as f32 * 7.8 + 18.0) * dpi).clamp(s(62.0, dpi), s(165.0, dpi));
    let app_name = D2D_RECT_F {
        left: x,
        top,
        right: x + app_w,
        bottom: bot,
    };
    x = app_name.right + s(4.0, dpi);

    let labels = ["File", "Edit", "View", "Window"];
    let mut menus = [D2D_RECT_F::default(); 4];
    for (i, lbl) in labels.iter().enumerate() {
        let mw = (lbl.len() as f32 * 7.2 + 18.0) * dpi;
        menus[i] = D2D_RECT_F {
            left: x,
            top,
            right: x + mw,
            bottom: bot,
        };
        x = menus[i].right + s(2.0, dpi);
    }

    // Right side (from right to left)
    let mut rx = w - s(10.0, dpi);
    let clock_w = s(98.0, dpi);
    let clock = D2D_RECT_F {
        left: rx - clock_w,
        top,
        right: rx,
        bottom: bot,
    };
    rx = clock.left - s(4.0, dpi);

    let cc_w = s(32.0, dpi);
    let control_center = D2D_RECT_F {
        left: rx - cc_w,
        top,
        right: rx,
        bottom: bot,
    };
    rx = control_center.left - s(4.0, dpi);

    let battery = if st.snapshot.battery_percent.is_some() {
        let bw = s(52.0, dpi);
        let r = D2D_RECT_F {
            left: rx - bw,
            top,
            right: rx,
            bottom: bot,
        };
        rx = r.left - s(4.0, dpi);
        Some(r)
    } else {
        None
    };

    let wifi_w = s(30.0, dpi);
    let wifi = D2D_RECT_F {
        left: rx - wifi_w,
        top,
        right: rx,
        bottom: bot,
    };

    BarLayout {
        logo,
        app_name,
        menus,
        wifi,
        battery,
        control_center,
        clock,
    }
}

fn hit(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn open_shell_target(target: &str) {
    let mut wide: Vec<u16> = target.encode_utf16().collect();
    wide.push(0);
    unsafe {
        let _ = ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), None, None, SW_SHOW);
    }
}

fn show_tahoe_system_menu(hwnd: HWND, st: &MenuBarState, anchor_x: i32, anchor_y: i32) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        let _ = AppendMenuW(menu, MF_STRING, 1, w!("Open GlassForge Studio"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);

        let clear_flags = if st.config.preset == PRESET_CLEAR {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let mist_flags = if st.config.preset == PRESET_TINTED {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let mid_flags = if st.config.preset == PRESET_MIDNIGHT {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let _ = AppendMenuW(menu, clear_flags, 10, w!("Preset: Clear Glass"));
        let _ = AppendMenuW(menu, mist_flags, 11, w!("Preset: Tinted Mist"));
        let _ = AppendMenuW(menu, mid_flags, 12, w!("Preset: Midnight Glass"));

        let icon_flags = if st.config.clear_glass_icons != 0 {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let _ = AppendMenuW(menu, icon_flags, 13, w!("Clear Glass App Icons"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_STRING, 20, w!("System Settings..."));
        let _ = AppendMenuW(menu, MF_STRING, 21, w!("Activity Monitor (Task Manager)"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_STRING, 30, w!("Restore Windows 11 Shell"));
        let _ = AppendMenuW(menu, MF_STRING, 31, w!("Quit GlassForge"));

        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
            anchor_x,
            anchor_y,
            0,
            hwnd,
            None,
        )
        .0 as u32;
        let _ = DestroyMenu(menu);

        match cmd {
            1 => dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0),
            10 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_CLEAR),
            11 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_TINTED),
            12 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_MIDNIGHT),
            13 => dispatch_host_action(HOST_ACTION_TOGGLE_CLEAR_ICONS, 0),
            20 => open_shell_target("ms-settings:"),
            21 => open_shell_target("taskmgr.exe"),
            30 => dispatch_host_action(HOST_ACTION_RESTORE_SHELL, 0),
            31 => dispatch_host_action(HOST_ACTION_QUIT_APP, 0),
            _ => {}
        }
    }
}

fn show_dropdown_menu(hwnd: HWND, idx: usize, anchor_x: i32, anchor_y: i32) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        match idx {
            0 => {
                // File
                let _ = AppendMenuW(menu, MF_STRING, 101, w!("New Finder Window"));
                let _ = AppendMenuW(menu, MF_STRING, 102, w!("New Terminal Window"));
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
                let _ = AppendMenuW(menu, MF_STRING, 103, w!("Open GlassForge Studio"));
            }
            1 => {
                // Edit
                let _ = AppendMenuW(menu, MF_STRING, 201, w!("Open Clipboard Settings"));
                let _ = AppendMenuW(menu, MF_STRING, 202, w!("Open Personalization"));
            }
            2 => {
                // View
                let _ = AppendMenuW(menu, MF_STRING, 301, w!("Clear Glass Mode"));
                let _ = AppendMenuW(menu, MF_STRING, 302, w!("Tinted Mist Mode"));
                let _ = AppendMenuW(menu, MF_STRING, 303, w!("Midnight Glass Mode"));
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
                let _ = AppendMenuW(menu, MF_STRING, 304, w!("Toggle Clear Glass Icons"));
            }
            _ => {
                // Window
                let _ = AppendMenuW(menu, MF_STRING, 401, w!("Open GlassForge Studio"));
                let _ = AppendMenuW(menu, MF_STRING, 402, w!("Task Manager"));
                let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
                let _ = AppendMenuW(menu, MF_STRING, 403, w!("Restore Windows 11 Taskbar"));
            }
        }
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD,
            anchor_x,
            anchor_y,
            0,
            hwnd,
            None,
        )
        .0 as u32;
        let _ = DestroyMenu(menu);

        match cmd {
            101 => open_shell_target("explorer.exe"),
            102 => open_shell_target("wt.exe"),
            103 | 401 => dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0),
            201 => open_shell_target("ms-settings:clipboard"),
            202 => open_shell_target("ms-settings:personalization"),
            301 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_CLEAR),
            302 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_TINTED),
            303 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_MIDNIGHT),
            304 => dispatch_host_action(HOST_ACTION_TOGGLE_CLEAR_ICONS, 0),
            402 => open_shell_target("taskmgr.exe"),
            403 => dispatch_host_action(HOST_ACTION_RESTORE_SHELL, 0),
            _ => {}
        }
    }
}

fn paint_menubar(hwnd: HWND, st: &mut MenuBarState) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);

    let layout = compute_layout(st, w as f32, h as f32);

    if let Some(canvas) = st.canvas.as_mut() {
        if canvas.begin_draw(w, h) {
            let wf = w as f32;
            let hf = h as f32;
            let dpi = st.dpi_scale;
            let pal = st.config.palette();

            // macOS Tahoe menu bar uses rich dark-translucent bar on Midnight / Clear contrast-safe tint
            let dark_text = !pal.is_dark && st.config.preset == PRESET_TINTED;
            let bg_alpha = ((st.config.opacity_percent as f32 / 100.0) * 0.62).clamp(0.24, 0.72);
            let bg_brush = if dark_text {
                canvas.solid_brush(0.86, 0.91, 0.85, bg_alpha)
            } else {
                canvas.solid_brush(0.067, 0.078, 0.082, bg_alpha)
            };
            if let Ok(bg) = bg_brush {
                unsafe {
                    canvas.rt.FillRectangle(
                        &D2D_RECT_F {
                            left: 0.0,
                            top: 0.0,
                            right: wf,
                            bottom: hf,
                        },
                        &bg,
                    );
                }
            }

            // Specular bottom glass hairline
            let hairline_alpha = if dark_text { 0.35 } else { 0.18 };
            if let Ok(line_brush) = canvas.solid_brush(1.0, 1.0, 1.0, hairline_alpha) {
                unsafe {
                    canvas.rt.DrawLine(
                        D2D_POINT_2F { x: 0.0, y: hf - 0.5 },
                        D2D_POINT_2F { x: wf, y: hf - 0.5 },
                        &line_brush,
                        1.0,
                        None,
                    );
                }
            }

            let (fg_r, fg_g, fg_b) = if dark_text {
                (0.09, 0.11, 0.10)
            } else {
                (0.93, 0.95, 0.96)
            };
            let hover_alpha = if dark_text { 0.12 } else { 0.16 };

            if let (
                Ok(fg_brush),
                Ok(muted_brush),
                Ok(hover_brush),
                Ok(accent_brush),
                Ok(bold_fmt),
                Ok(reg_fmt),
                Ok(clock_fmt),
            ) = (
                canvas.solid_brush(fg_r, fg_g, fg_b, 0.96),
                canvas.solid_brush(fg_r, fg_g, fg_b, 0.82),
                canvas.solid_brush(fg_r, fg_g, fg_b, hover_alpha),
                canvas.solid_brush(0.47, 0.86, 0.55, 0.95),
                canvas.text_format(
                    w!("Segoe UI Variable Text"),
                    s(12.5, dpi),
                    DWRITE_FONT_WEIGHT_BOLD,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                ),
                canvas.text_format(
                    w!("Segoe UI Variable Text"),
                    s(12.5, dpi),
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                ),
                canvas.text_format(
                    w!("Segoe UI Variable Text"),
                    s(12.0, dpi),
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_TEXT_ALIGNMENT_TRAILING,
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                ),
            ) {
                let draw_hover = |id: i32, rect: D2D_RECT_F| {
                    if st.hover_item == id {
                        unsafe {
                            canvas.rt.FillRoundedRectangle(
                                &D2D1_ROUNDED_RECT {
                                    rect,
                                    radiusX: s(6.0, dpi),
                                    radiusY: s(6.0, dpi),
                                },
                                &hover_brush,
                            );
                        }
                    }
                };

                // 0: Tahoe Liquid Glass Prism Emblem
                draw_hover(0, layout.logo);
                let cx = (layout.logo.left + layout.logo.right) * 0.5;
                let cy = (layout.logo.top + layout.logo.bottom) * 0.5;
                let r_outer = s(6.5, dpi);
                let r_inner = s(3.0, dpi);
                unsafe {
                    canvas.rt.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F { x: cx, y: cy },
                            radiusX: r_outer,
                            radiusY: r_outer,
                        },
                        &fg_brush,
                        1.5 * dpi,
                        None,
                    );
                    canvas.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F { x: cx, y: cy },
                            radiusX: r_inner,
                            radiusY: r_inner,
                        },
                        &accent_brush,
                    );
                }

                // 1: Active App Name
                draw_hover(1, layout.app_name);
                canvas.draw_text(&st.snapshot.active_app, &bold_fmt, layout.app_name, &fg_brush);

                // 2..5: Menus
                let labels = ["File", "Edit", "View", "Window"];
                for (i, lbl) in labels.iter().enumerate() {
                    draw_hover((2 + i) as i32, layout.menus[i]);
                    canvas.draw_text(lbl, &reg_fmt, layout.menus[i], &muted_brush);
                }

                // 10: Wi-Fi Icon (3 stacked rounded bars/dot)
                draw_hover(10, layout.wifi);
                let wcx = (layout.wifi.left + layout.wifi.right) * 0.5;
                let wcy = (layout.wifi.top + layout.wifi.bottom) * 0.5 + s(3.5, dpi);
                let wifi_col = if st.snapshot.wifi_connected {
                    &fg_brush
                } else {
                    &muted_brush
                };
                unsafe {
                    canvas.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F { x: wcx, y: wcy },
                            radiusX: s(1.6, dpi),
                            radiusY: s(1.6, dpi),
                        },
                        wifi_col,
                    );
                    for (idx, span) in [(1, 4.5f32), (2, 7.5f32)] {
                        let y_arc = wcy - s(idx as f32 * 3.0, dpi);
                        let half = s(span, dpi);
                        canvas.rt.DrawLine(
                            D2D_POINT_2F {
                                x: wcx - half,
                                y: y_arc + s(1.0, dpi),
                            },
                            D2D_POINT_2F {
                                x: wcx,
                                y: y_arc - s(1.2, dpi),
                            },
                            wifi_col,
                            1.4 * dpi,
                            None,
                        );
                        canvas.rt.DrawLine(
                            D2D_POINT_2F {
                                x: wcx,
                                y: y_arc - s(1.2, dpi),
                            },
                            D2D_POINT_2F {
                                x: wcx + half,
                                y: y_arc + s(1.0, dpi),
                            },
                            wifi_col,
                            1.4 * dpi,
                            None,
                        );
                    }
                }

                // 11: Battery (if laptop/battery detected)
                if let (Some(b_rect), Some(pct)) = (layout.battery, st.snapshot.battery_percent) {
                    draw_hover(11, b_rect);
                    let txt = if st.snapshot.battery_charging {
                        format!("{}%⚡", pct)
                    } else {
                        format!("{}%", pct)
                    };
                    if let Ok(bfmt) = canvas.text_format(
                        w!("Segoe UI Variable Text"),
                        s(11.5, dpi),
                        DWRITE_FONT_WEIGHT_MEDIUM,
                        DWRITE_TEXT_ALIGNMENT_LEADING,
                        DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                    ) {
                        canvas.draw_text(
                            &txt,
                            &bfmt,
                            D2D_RECT_F {
                                left: b_rect.left + s(6.0, dpi),
                                top: b_rect.top,
                                right: b_rect.right,
                                bottom: b_rect.bottom,
                            },
                            &fg_brush,
                        );
                    }
                }

                // 12: macOS Control Center double-toggle glyph
                draw_hover(12, layout.control_center);
                let ccx = (layout.control_center.left + layout.control_center.right) * 0.5;
                let ccy = (layout.control_center.top + layout.control_center.bottom) * 0.5;
                let pill_w = s(13.0, dpi);
                let pill_h = s(4.8, dpi);
                let top_pill = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: ccx - pill_w * 0.5,
                        top: ccy - pill_h - s(1.2, dpi),
                        right: ccx + pill_w * 0.5,
                        bottom: ccy - s(1.2, dpi),
                    },
                    radiusX: pill_h * 0.5,
                    radiusY: pill_h * 0.5,
                };
                let bot_pill = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: ccx - pill_w * 0.5,
                        top: ccy + s(1.2, dpi),
                        right: ccx + pill_w * 0.5,
                        bottom: ccy + pill_h + s(1.2, dpi),
                    },
                    radiusX: pill_h * 0.5,
                    radiusY: pill_h * 0.5,
                };
                unsafe {
                    canvas.rt.DrawRoundedRectangle(&top_pill, &fg_brush, 1.2 * dpi, None);
                    canvas.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F {
                                x: top_pill.rect.right - pill_h * 0.5,
                                y: (top_pill.rect.top + top_pill.rect.bottom) * 0.5,
                            },
                            radiusX: pill_h * 0.45,
                            radiusY: pill_h * 0.45,
                        },
                        &fg_brush,
                    );
                    canvas.rt.DrawRoundedRectangle(&bot_pill, &fg_brush, 1.2 * dpi, None);
                    canvas.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F {
                                x: bot_pill.rect.left + pill_h * 0.5,
                                y: (bot_pill.rect.top + bot_pill.rect.bottom) * 0.5,
                            },
                            radiusX: pill_h * 0.45,
                            radiusY: pill_h * 0.45,
                        },
                        &fg_brush,
                    );
                }

                // 13: Live Clock
                draw_hover(13, layout.clock);
                canvas.draw_text(
                    &st.snapshot.clock_text,
                    &clock_fmt,
                    D2D_RECT_F {
                        left: layout.clock.left,
                        top: layout.clock.top,
                        right: layout.clock.right - s(6.0, dpi),
                        bottom: layout.clock.bottom,
                    },
                    &fg_brush,
                );
            }

            canvas.end_draw_to_hdc(hdc);
        }
    }

    unsafe {
        let _ = EndPaint(hwnd, &ps);
    }
}

unsafe extern "system" fn menubar_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut MenuBarState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_PAINT => {
            paint_menubar(hwnd, st);
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_REFRESH {
                let next = query_system_snapshot(&st.snapshot.active_app);
                let changed = next.active_app != st.snapshot.active_app
                    || next.clock_text != st.snapshot.clock_text
                    || next.wifi_connected != st.snapshot.wifi_connected
                    || next.battery_percent != st.snapshot.battery_percent;
                st.snapshot = next;
                if let Some(cc) = &st.control_center {
                    cc.update(st.config, st.snapshot.clone());
                }
                if changed {
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
            LRESULT(0)
        }
        WM_MENUBAR_UPDATE => {
            let cfg_ptr = lparam.0 as *mut GlassConfig;
            if !cfg_ptr.is_null() {
                let new_cfg = *Box::from_raw(cfg_ptr);
                st.config = new_cfg;
                apply_overlay_acrylic(hwnd, &st.config, 0.78, false);
                if let Some(cc) = &st.control_center {
                    cc.update(st.config, st.snapshot.clone());
                }
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_MENUBAR_STOP => {
            if let Some(cc) = &st.control_center {
                cc.hide();
            }
            let _ = KillTimer(hwnd, TIMER_REFRESH);
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let mut tme = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            let _ = TrackMouseEvent(&mut tme);
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let layout = compute_layout(st, (rc.right - rc.left) as f32, (rc.bottom - rc.top) as f32);

            let idx = if hit(&layout.logo, x, y) {
                0
            } else if hit(&layout.app_name, x, y) {
                1
            } else if hit(&layout.menus[0], x, y) {
                2
            } else if hit(&layout.menus[1], x, y) {
                3
            } else if hit(&layout.menus[2], x, y) {
                4
            } else if hit(&layout.menus[3], x, y) {
                5
            } else if hit(&layout.wifi, x, y) {
                10
            } else if layout.battery.as_ref().is_some_and(|r| hit(r, x, y)) {
                11
            } else if hit(&layout.control_center, x, y) {
                12
            } else if hit(&layout.clock, x, y) {
                13
            } else {
                -1
            };

            if idx != st.hover_item {
                st.hover_item = idx;
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            if st.hover_item != -1 {
                st.hover_item = -1;
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let layout = compute_layout(st, (rc.right - rc.left) as f32, (rc.bottom - rc.top) as f32);
            let anchor_y = st.bar_h;

            let _ = POINT {
                x: x as i32,
                y: y as i32,
            };

            if hit(&layout.logo, x, y) || hit(&layout.app_name, x, y) {
                show_tahoe_system_menu(hwnd, st, layout.logo.left as i32, anchor_y);
            } else if hit(&layout.menus[0], x, y) {
                show_dropdown_menu(hwnd, 0, layout.menus[0].left as i32, anchor_y);
            } else if hit(&layout.menus[1], x, y) {
                show_dropdown_menu(hwnd, 1, layout.menus[1].left as i32, anchor_y);
            } else if hit(&layout.menus[2], x, y) {
                show_dropdown_menu(hwnd, 2, layout.menus[2].left as i32, anchor_y);
            } else if hit(&layout.menus[3], x, y) {
                show_dropdown_menu(hwnd, 3, layout.menus[3].left as i32, anchor_y);
            } else if hit(&layout.wifi, x, y) {
                open_shell_target("ms-settings:network-wifi");
            } else if layout.battery.as_ref().is_some_and(|r| hit(r, x, y)) {
                open_shell_target("ms-settings:powersleep");
            } else if hit(&layout.control_center, x, y) {
                if let Some(cc) = &st.control_center {
                    cc.toggle(st.screen_w, st.bar_h);
                }
            } else if hit(&layout.clock, x, y) {
                open_shell_target("ms-settings:dateandtime");
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
