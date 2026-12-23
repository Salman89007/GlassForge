use std::sync::OnceLock;
use std::time::Instant;

use glassforge_common::graphics::{capture_blurred_desktop_bgra, GlassCanvas};
use glassforge_common::icons::{
    draw_battery_capsule, draw_bluetooth_rune, draw_headphones_icon, draw_mute_slash,
    draw_padlock_icon, draw_speaker_icon, draw_tahoe_pill_slider, draw_wifi_signal,
};
use glassforge_common::system::{
    connect_wifi_network, disconnect_wifi_network, get_master_volume_pct, get_radio_states,
    is_master_muted, lock_workstation, open_shell_target, query_audio_output_devices,
    query_bluetooth_devices, query_memory_usage, query_wifi_networks, query_wifi_ssid,
    set_bluetooth_device_connected, set_bluetooth_radio, set_default_audio_output_device,
    set_display_brightness_pct, set_master_volume_pct, set_wifi_radio, tile_foreground_window,
    toggle_master_mute, trigger_wifi_scan, AudioDeviceKind, AudioOutputDevice,
    BluetoothDeviceInfo, BluetoothDeviceKind, WifiNetworkInfo, TILE_CENTER, TILE_FILL, TILE_LEFT,
    TILE_RIGHT,
};
use glassforge_common::{
    GlassConfig, CC_STYLE_MACOS, CC_STYLE_TAHOE_MODULAR, HOST_ACTION_OPEN_ABOUT_MAC,
    HOST_ACTION_OPEN_APP_SWITCHER, HOST_ACTION_OPEN_LAUNCHPAD, HOST_ACTION_OPEN_MISSION_CONTROL,
    HOST_ACTION_OPEN_SPOTLIGHT, HOST_ACTION_OPEN_STUDIO, HOST_ACTION_OPEN_TRAY_MANAGER,
    HOST_ACTION_QUIT_APP, HOST_ACTION_RESTORE_SHELL, HOST_ACTION_SET_BRIGHTNESS,
    HOST_ACTION_SET_CC_STYLE, HOST_ACTION_SET_ICON_STYLE, HOST_ACTION_SET_PRESET,
    HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT, HOST_ACTION_TOGGLE_STAGE_MANAGER, ICON_STYLE_CLEAR,
    ICON_STYLE_DARK, ICON_STYLE_DEFAULT, ICON_STYLE_TINTED, PRESET_CLEAR, PRESET_MIDNIGHT,
    PRESET_TINTED,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{D2D_POINT_2F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::{D2D1_ELLIPSE, D2D1_ROUNDED_RECT};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture, VK_ESCAPE};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, IsWindow, IsWindowVisible,
    KillTimer, LoadCursorW, PostMessageW, RegisterClassW, SetTimer, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW,
    SWP_NOACTIVATE, SW_HIDE, SW_MINIMIZE, SW_SHOW, WA_INACTIVE, WM_ACTIVATE, WM_CLOSE, WM_KEYDOWN,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_TIMER, WNDCLASSW, WS_EX_LAYERED,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::dispatch_host_action;
use crate::system_info::SystemSnapshot;

const MENU_POPUP_CLASS: PCWSTR = w!("GlassForgeMenuPopupWnd");
const TIMER_MENU_ANIM: usize = 401;
const TIMER_LIVE_REFRESH: usize = 402;
static CLASS_REG: OnceLock<()> = OnceLock::new();

#[derive(Clone)]
pub struct GlassMenuItem {
    pub id: u32,
    pub label: String,
    pub shortcut: &'static str,
    pub checked: bool,
    pub separator_after: bool,
    pub danger: bool,
}

impl GlassMenuItem {
    pub fn new(
        id: u32,
        label: impl Into<String>,
        shortcut: &'static str,
        checked: bool,
        separator_after: bool,
        danger: bool,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            shortcut,
            checked,
            separator_after,
            danger,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PopupKind {
    Menu,
    WifiPopover,
    BluetoothPopover,
    BatteryPopover,
    VolumePopover,
}

struct MenuPopupState {
    config: GlassConfig,
    snapshot: SystemSnapshot,
    dpi: f32,
    kind: PopupKind,
    menu_slot_id: i32,
    items: Vec<GlassMenuItem>,
    wifi_networks: Vec<WifiNetworkInfo>,
    bt_devices: Vec<BluetoothDeviceInfo>,
    audio_devices: Vec<AudioOutputDevice>,
    low_power_mode: bool,
    status_banner: Option<String>,
    hover_idx: i32,
    dragging_volume: bool,
    anchor_right_x: i32,
    anchor_y: i32,
    screen_w: i32,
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
                280,
                260,
                None,
                None,
                hinst,
                None,
            )
            .ok()?;

            let state_ptr = Box::into_raw(Box::new(MenuPopupState {
                config,
                snapshot: SystemSnapshot::default(),
                dpi,
                kind: PopupKind::Menu,
                menu_slot_id: -1,
                items: Vec::new(),
                wifi_networks: Vec::new(),
                bt_devices: Vec::new(),
                audio_devices: Vec::new(),
                low_power_mode: false,
                status_banner: None,
                hover_idx: -1,
                dragging_volume: false,
                anchor_right_x: 0,
                anchor_y: 0,
                screen_w: 1920,
                screen_x: 0,
                screen_y: 0,
                win_w: 280,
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

    pub fn current_slot_id(&self) -> i32 {
        unsafe {
            if self.is_visible() && !self.state_ptr.is_null() {
                (*self.state_ptr).menu_slot_id
            } else {
                -1
            }
        }
    }

    pub fn show_menu(
        &self,
        config: GlassConfig,
        snapshot: SystemSnapshot,
        slot_id: i32,
        items: Vec<GlassMenuItem>,
        anchor_x: i32,
        anchor_y: i32,
        screen_w: i32,
    ) {
        unsafe {
            let st = &mut *self.state_ptr;
            st.config = config;
            st.snapshot = snapshot;
            st.kind = PopupKind::Menu;
            st.menu_slot_id = slot_id;
            st.items = items;
            st.status_banner = None;
            st.hover_idx = -1;
            st.dragging_volume = false;
            st.anchor_right_x = anchor_x;
            st.anchor_y = anchor_y;
            st.screen_w = screen_w;
            let dpi = st.dpi;
            let pad = s(12.0, dpi);
            st.pad = pad;

            let card_w = s(276.0, dpi);
            let row_h = s(26.0, dpi);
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
            let y = anchor_y + s(3.0, dpi) as i32 - pad as i32;

            self.open_at(x, y, win_w, win_h);
        }
    }

    pub fn show_status_popover(
        &self,
        kind: PopupKind,
        slot_id: i32,
        config: GlassConfig,
        snapshot: SystemSnapshot,
        anchor_right_x: i32,
        anchor_y: i32,
        screen_w: i32,
    ) {
        unsafe {
            let st = &mut *self.state_ptr;
            st.config = config;
            st.snapshot = snapshot;
            st.kind = kind;
            st.menu_slot_id = slot_id;
            st.items.clear();
            st.status_banner = None;
            st.hover_idx = -1;
            st.dragging_volume = false;
            st.anchor_right_x = anchor_right_x;
            st.anchor_y = anchor_y;
            st.screen_w = screen_w;
            st.pad = s(12.0, st.dpi);

            refresh_live_popover_data(st);
            let (win_w, win_h) = compute_popover_window_size(st);
            let x = (anchor_right_x - win_w + st.pad as i32)
                .clamp(4, (screen_w - win_w - 4).max(4));
            let y = anchor_y + s(3.0, st.dpi) as i32 - st.pad as i32;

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
        render_popup(self.hwnd, st, 0.12);
        let _ = ShowWindow(self.hwnd, SW_SHOW);
        glassforge_common::system::force_foreground_window(self.hwnd);
        let _ = SetTimer(self.hwnd, TIMER_MENU_ANIM, 16, None);
    }

    pub fn hide(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_MENU_ANIM);
            let _ = KillTimer(self.hwnd, TIMER_LIVE_REFRESH);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
            if !self.state_ptr.is_null() {
                (*self.state_ptr).menu_slot_id = -1;
            }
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
                let _ = KillTimer(self.hwnd, TIMER_LIVE_REFRESH);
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

fn refresh_live_popover_data(st: &mut MenuPopupState) {
    match st.kind {
        PopupKind::WifiPopover => {
            let radios = get_radio_states();
            if radios.wifi_available {
                st.snapshot.wifi_available = true;
                st.snapshot.wifi_radio_on = radios.wifi_on;
            }
            if st.snapshot.wifi_radio_on {
                let mut nets = query_wifi_networks();
                nets.truncate(6);
                if let Some(conn) = nets.iter().find(|n| n.connected) {
                    st.snapshot.wifi_connected = true;
                    st.snapshot.wifi_ssid = conn.ssid.clone();
                } else if let Some(ssid) = query_wifi_ssid() {
                    st.snapshot.wifi_connected = true;
                    st.snapshot.wifi_ssid = ssid;
                } else {
                    st.snapshot.wifi_connected = false;
                    st.snapshot.wifi_ssid = "Not Connected".to_string();
                }
                st.wifi_networks = nets;
            } else {
                st.snapshot.wifi_connected = false;
                st.snapshot.wifi_ssid = "Off".to_string();
                st.wifi_networks.clear();
            }
        }
        PopupKind::BluetoothPopover => {
            let radios = get_radio_states();
            if radios.bluetooth_available {
                st.snapshot.bt_available = true;
                st.snapshot.bt_radio_on = radios.bluetooth_on;
            }
            if st.snapshot.bt_radio_on {
                let mut devs = query_bluetooth_devices();
                devs.truncate(6);
                st.snapshot.bt_connected_count = devs.iter().filter(|d| d.connected).count();
                st.bt_devices = devs;
            } else {
                st.snapshot.bt_connected_count = 0;
                st.bt_devices.clear();
            }
        }
        PopupKind::VolumePopover => {
            if let Some(v) = get_master_volume_pct() {
                st.snapshot.volume_pct = v;
            }
            st.snapshot.volume_muted = is_master_muted();
            let mut devs = query_audio_output_devices();
            devs.truncate(6);
            if let Some(def) = devs.iter().find(|d| d.is_default) {
                st.snapshot.active_audio_device = def.name.clone();
            }
            st.audio_devices = devs;
        }
        PopupKind::BatteryPopover => {
            st.low_power_mode = st.snapshot.brightness_pct <= 50;
        }
        PopupKind::Menu => {}
    }
}

fn compute_popover_window_size(st: &MenuPopupState) -> (i32, i32) {
    let dpi = st.dpi;
    let pad = st.pad;
    let (card_w, card_h) = match st.kind {
        PopupKind::WifiPopover => {
            let rows = if !st.snapshot.wifi_radio_on {
                0
            } else {
                st.wifi_networks.len().clamp(1, 6)
            };
            let list_h = if !st.snapshot.wifi_radio_on {
                s(42.0, dpi)
            } else {
                s(24.0, dpi) + rows as f32 * s(36.0, dpi)
            };
            let footer_h = if st.snapshot.wifi_radio_on {
                s(38.0, dpi)
            } else {
                s(10.0, dpi)
            };
            (s(298.0, dpi), s(52.0, dpi) + list_h + footer_h)
        }
        PopupKind::BluetoothPopover => {
            let rows = if !st.snapshot.bt_radio_on {
                0
            } else {
                st.bt_devices.len().clamp(1, 6)
            };
            let list_h = if !st.snapshot.bt_radio_on {
                s(42.0, dpi)
            } else {
                s(24.0, dpi) + rows as f32 * s(36.0, dpi)
            };
            let footer_h = if st.snapshot.bt_radio_on {
                s(38.0, dpi)
            } else {
                s(10.0, dpi)
            };
            (s(298.0, dpi), s(52.0, dpi) + list_h + footer_h)
        }
        PopupKind::VolumePopover => {
            let rows = st.audio_devices.len().clamp(1, 6);
            (
                s(306.0, dpi),
                s(112.0, dpi) + rows as f32 * s(34.0, dpi) + s(12.0, dpi),
            )
        }
        PopupKind::BatteryPopover => (s(284.0, dpi), s(188.0, dpi)),
        PopupKind::Menu => (s(276.0, dpi), s(200.0, dpi)),
    };
    (
        (card_w + pad * 2.0).round() as i32,
        (card_h + pad * 2.0).round() as i32,
    )
}

unsafe fn resize_and_rerender_popover(hwnd: HWND, st: &mut MenuPopupState) {
    let (new_w, new_h) = compute_popover_window_size(st);
    let new_x = (st.anchor_right_x - new_w + st.pad as i32)
        .clamp(4, (st.screen_w - new_w - 4).max(4));
    let new_y = st.anchor_y + s(3.0, st.dpi) as i32 - st.pad as i32;
    if new_w != st.win_w || new_h != st.win_h || new_x != st.screen_x {
        st.win_w = new_w;
        st.win_h = new_h;
        st.screen_x = new_x;
        st.screen_y = new_y;
        let _ = ShowWindow(hwnd, SW_HIDE);
        st.backdrop = capture_blurred_desktop_bgra(
            new_x,
            new_y,
            new_w,
            new_h,
            st.config.blur_sigma.max(24),
            1.16,
        );
        let _ = SetWindowPos(hwnd, HWND_TOPMOST, new_x, new_y, new_w, new_h, SWP_NOACTIVATE);
        render_popup(hwnd, st, 1.0);
        let _ = ShowWindow(hwnd, SW_SHOW);
    } else {
        render_popup(hwnd, st, 1.0);
    }
}

fn compute_item_rects(st: &MenuPopupState) -> Vec<D2D_RECT_F> {
    let dpi = st.dpi;
    let pad = st.pad;
    let card_l = pad;
    let card_r = st.win_w as f32 - pad;
    let row_h = s(26.0, dpi);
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

struct PopoverZones {
    switch_rc: D2D_RECT_F,
    mute_btn: D2D_RECT_F,
    slider_track: D2D_RECT_F,
    rows: Vec<D2D_RECT_F>,
    footer_btn: Option<D2D_RECT_F>,
}

fn compute_popover_zones(st: &MenuPopupState) -> PopoverZones {
    let dpi = st.dpi;
    let pad = st.pad;
    let card_l = pad;
    let card_r = st.win_w as f32 - pad;
    let l = card_l + s(14.0, dpi);
    let r = card_r - s(14.0, dpi);
    let top = pad + s(12.0, dpi);

    let switch_rc = D2D_RECT_F {
        left: r - s(40.0, dpi),
        top: top + s(1.0, dpi),
        right: r,
        bottom: top + s(23.0, dpi),
    };
    let mute_btn = D2D_RECT_F {
        left: l,
        top: top + s(34.0, dpi),
        right: l + s(24.0, dpi),
        bottom: top + s(58.0, dpi),
    };
    let slider_track = D2D_RECT_F {
        left: l + s(28.0, dpi),
        top: top + s(34.0, dpi),
        right: r - s(24.0, dpi),
        bottom: top + s(58.0, dpi),
    };

    let mut rows = Vec::new();
    let mut footer_btn = None;

    match st.kind {
        PopupKind::WifiPopover => {
            if st.snapshot.wifi_radio_on {
                let d1 = top + s(34.0, dpi);
                let mut y = d1 + s(24.0, dpi);
                let count = st.wifi_networks.len().min(6);
                for _ in 0..count {
                    rows.push(D2D_RECT_F {
                        left: card_l + s(7.0, dpi),
                        top: y,
                        right: card_r - s(7.0, dpi),
                        bottom: y + s(34.0, dpi),
                    });
                    y += s(36.0, dpi);
                }
                if count == 0 {
                    y += s(36.0, dpi);
                }
                footer_btn = Some(D2D_RECT_F {
                    left: card_l + s(7.0, dpi),
                    top: y + s(8.0, dpi),
                    right: card_r - s(7.0, dpi),
                    bottom: y + s(34.0, dpi),
                });
            }
        }
        PopupKind::BluetoothPopover => {
            if st.snapshot.bt_radio_on {
                let d1 = top + s(34.0, dpi);
                let mut y = d1 + s(24.0, dpi);
                let count = st.bt_devices.len().min(6);
                for _ in 0..count {
                    rows.push(D2D_RECT_F {
                        left: card_l + s(7.0, dpi),
                        top: y,
                        right: card_r - s(7.0, dpi),
                        bottom: y + s(34.0, dpi),
                    });
                    y += s(36.0, dpi);
                }
                if count == 0 {
                    y += s(36.0, dpi);
                }
                footer_btn = Some(D2D_RECT_F {
                    left: card_l + s(7.0, dpi),
                    top: y + s(8.0, dpi),
                    right: card_r - s(7.0, dpi),
                    bottom: y + s(34.0, dpi),
                });
            }
        }
        PopupKind::VolumePopover => {
            let d1 = slider_track.bottom + s(12.0, dpi);
            let mut y = d1 + s(26.0, dpi);
            for _ in 0..st.audio_devices.len().min(6) {
                rows.push(D2D_RECT_F {
                    left: card_l + s(7.0, dpi),
                    top: y,
                    right: card_r - s(7.0, dpi),
                    bottom: y + s(32.0, dpi),
                });
                y += s(34.0, dpi);
            }
        }
        PopupKind::BatteryPopover => {
            let d2 = top + s(112.0, dpi);
            footer_btn = Some(D2D_RECT_F {
                left: card_l + s(7.0, dpi),
                top: d2 + s(10.0, dpi),
                right: card_r - s(7.0, dpi),
                bottom: d2 + s(40.0, dpi),
            });
        }
        PopupKind::Menu => {}
    }

    PopoverZones {
        switch_rc,
        mute_btn,
        slider_track,
        rows,
        footer_btn,
    }
}

fn draw_macos_switch(
    canvas: &GlassCanvas,
    rc: D2D_RECT_F,
    on: bool,
    accent: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
    off_b: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
    white_b: &windows::Win32::Graphics::Direct2D::ID2D1SolidColorBrush,
) {
    let h = rc.bottom - rc.top;
    unsafe {
        canvas.rt.FillRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: rc,
                radiusX: h * 0.5,
                radiusY: h * 0.5,
            },
            if on { accent } else { off_b },
        );
        let knob_x = if on { rc.right - h * 0.5 } else { rc.left + h * 0.5 };
        canvas.rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F {
                    x: knob_x,
                    y: (rc.top + rc.bottom) * 0.5,
                },
                radiusX: h * 0.41,
                radiusY: h * 0.41,
            },
            white_b,
        );
    }
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        t.push('…');
        t
    }
}

fn render_popup(hwnd: HWND, st: &mut MenuPopupState, anim_p: f32) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi;
    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let slide_y = ((1.0 - ease) * -s(6.0, dpi)).round() as i32;
    let alpha_u8 = (ease * 255.0).round().clamp(18.0, 255.0) as u8;

    let item_rects = if st.kind == PopupKind::Menu {
        compute_item_rects(st)
    } else {
        Vec::new()
    };
    let pz = compute_popover_zones(st);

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
    let card_rc = D2D_RECT_F {
        left: st.pad,
        top: st.pad,
        right: wf - st.pad,
        bottom: hf - st.pad,
    };

    let is_dark = st.config.effective_is_dark();
    // Tahoe 26 Liquid Glass rounder menu & popover corners (`full_02m25s.png`)
    let radius = match st.kind {
        PopupKind::Menu => s(14.0, dpi),
        _ => s(18.0, dpi),
    };
    canvas.draw_tahoe_liquid_glass(
        card_rc,
        radius,
        &st.config,
        bmp_opt.as_ref().map(|b| (b, full_rc)),
        if is_dark { 2.25 } else { 2.65 },
        true,
        dpi,
    );

    let (tr, tg, tb) = if is_dark { (0.95, 0.96, 0.98) } else { (0.09, 0.10, 0.13) };
    let (mr, mg, mb) = if is_dark { (0.70, 0.74, 0.80) } else { (0.36, 0.40, 0.46) };
    let (ar, ag, ab) = st.config.accent_rgb_f(false);

    if let (
        Ok(text_b),
        Ok(muted_b),
        Ok(white_b),
        Ok(white_dim),
        Ok(accent_b),
        Ok(danger_b),
        Ok(sep_b),
        Ok(soft_b),
        Ok(lbl_fmt),
        Ok(bold_fmt),
        Ok(sc_fmt),
        Ok(center_fmt),
    ) = (
        canvas.solid_brush(tr, tg, tb, 0.96),
        canvas.solid_brush(mr, mg, mb, 0.86),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.98),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.80),
        canvas.solid_brush(ar, ag, ab, 0.96),
        canvas.solid_brush(0.88, 0.19, 0.22, 0.96),
        canvas.solid_brush(tr, tg, tb, if is_dark { 0.16 } else { 0.12 }),
        canvas.solid_brush(tr, tg, tb, if is_dark { 0.18 } else { 0.09 }),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(12.0, dpi),
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Display"),
            s(12.8, dpi),
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(10.8, dpi),
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_TRAILING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
        canvas.text_format(
            w!("Segoe UI Variable Text"),
            s(11.4, dpi),
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
        ),
    ) {
        let l = card_rc.left + s(14.0, dpi);
        let r = card_rc.right - s(14.0, dpi);
        let top = card_rc.top + s(12.0, dpi);

        match st.kind {
            PopupKind::Menu => {
                for (idx, (item, rc)) in st.items.iter().zip(item_rects.iter()).enumerate() {
                    let hovered = st.hover_idx == idx as i32;
                    if hovered {
                        // macOS 26 Tahoe rounded capsule-pill menu hover highlight (`full_02m25s.png`)
                        let pill = D2D1_ROUNDED_RECT {
                            rect: *rc,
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

                    let cx = rc.left + s(12.0, dpi);
                    let cy = (rc.top + rc.bottom) * 0.5;
                    if item.checked {
                        unsafe {
                            canvas.rt.DrawLine(
                                D2D_POINT_2F { x: cx - s(3.2, dpi), y: cy },
                                D2D_POINT_2F { x: cx - s(0.8, dpi), y: cy + s(2.6, dpi) },
                                fg,
                                1.6 * dpi,
                                None,
                            );
                            canvas.rt.DrawLine(
                                D2D_POINT_2F { x: cx - s(0.8, dpi), y: cy + s(2.6, dpi) },
                                D2D_POINT_2F { x: cx + s(3.8, dpi), y: cy - s(2.8, dpi) },
                                fg,
                                1.6 * dpi,
                                None,
                            );
                        }
                    }

                    canvas.draw_text(
                        &item.label,
                        &lbl_fmt,
                        D2D_RECT_F {
                            left: rc.left + s(24.0, dpi),
                            top: rc.top,
                            right: rc.right - s(10.0, dpi),
                            bottom: rc.bottom,
                        },
                        fg,
                    );

                    if !item.shortcut.is_empty() {
                        canvas.draw_text(
                            item.shortcut,
                            &sc_fmt,
                            D2D_RECT_F {
                                left: rc.left + s(24.0, dpi),
                                top: rc.top,
                                right: rc.right - s(10.0, dpi),
                                bottom: rc.bottom,
                            },
                            sc,
                        );
                    }

                    if item.separator_after {
                        let sy = rc.bottom + s(4.5, dpi);
                        unsafe {
                            canvas.rt.DrawLine(
                                D2D_POINT_2F { x: card_rc.left + s(12.0, dpi), y: sy },
                                D2D_POINT_2F { x: card_rc.right - s(12.0, dpi), y: sy },
                                &sep_b,
                                1.0,
                                None,
                            );
                        }
                    }
                }
            }

            PopupKind::WifiPopover => {
                // Header: Wi-Fi + REAL interactive ON/OFF toggle switch
                canvas.draw_text(
                    "Wi-Fi",
                    &bold_fmt,
                    D2D_RECT_F { left: l, top, right: r - s(50.0, dpi), bottom: top + s(24.0, dpi) },
                    &text_b,
                );
                draw_macos_switch(
                    canvas,
                    pz.switch_rc,
                    st.snapshot.wifi_radio_on,
                    &accent_b,
                    &sep_b,
                    &white_b,
                );

                let d1 = top + s(34.0, dpi);
                unsafe {
                    canvas.rt.DrawLine(D2D_POINT_2F { x: l, y: d1 }, D2D_POINT_2F { x: r, y: d1 }, &sep_b, 1.0, None);
                }

                if !st.snapshot.wifi_radio_on {
                    let msg = st
                        .status_banner
                        .as_deref()
                        .unwrap_or("Wi-Fi is Off — toggle switch above");
                    canvas.draw_text(
                        msg,
                        &lbl_fmt,
                        D2D_RECT_F { left: l, top: d1 + s(8.0, dpi), right: r, bottom: d1 + s(36.0, dpi) },
                        &muted_b,
                    );
                } else {
                    let sec_lbl = st.status_banner.as_deref().unwrap_or("Networks");
                    canvas.draw_text(
                        sec_lbl,
                        &lbl_fmt,
                        D2D_RECT_F { left: l, top: d1 + s(3.0, dpi), right: r, bottom: d1 + s(21.0, dpi) },
                        &muted_b,
                    );

                    if st.wifi_networks.is_empty() {
                        let fallback = if st.snapshot.wifi_connected {
                            format!("{} · Active Network", st.snapshot.wifi_ssid)
                        } else {
                            "No Wi-Fi networks detected".to_string()
                        };
                        canvas.draw_text(
                            &fallback,
                            &lbl_fmt,
                            D2D_RECT_F { left: l, top: d1 + s(26.0, dpi), right: r, bottom: d1 + s(56.0, dpi) },
                            &text_b,
                        );
                    } else {
                        for (i, (net, rc)) in st.wifi_networks.iter().zip(pz.rows.iter()).enumerate()
                        {
                            let hovered = st.hover_idx == (10 + i as i32);
                            if hovered {
                                unsafe {
                                    canvas.rt.FillRoundedRectangle(
                                        &D2D1_ROUNDED_RECT { rect: *rc, radiusX: s(9.0, dpi), radiusY: s(9.0, dpi) },
                                        &accent_b,
                                    );
                                }
                            }
                            let cy = (rc.top + rc.bottom) * 0.5;
                            let bx = rc.left + s(20.0, dpi);
                            let orb_b = if hovered {
                                &white_b
                            } else if net.connected {
                                &accent_b
                            } else {
                                &soft_b
                            };
                            let icon_b = if hovered {
                                &accent_b
                            } else if net.connected {
                                &white_b
                            } else {
                                &text_b
                            };
                            unsafe {
                                canvas.rt.FillEllipse(
                                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: bx, y: cy }, radiusX: s(13.0, dpi), radiusY: s(13.0, dpi) },
                                    orb_b,
                                );
                            }
                            draw_wifi_signal(
                                canvas,
                                bx,
                                cy,
                                s(13.5, dpi),
                                net.signal_quality,
                                true,
                                icon_b,
                                &sep_b,
                                1.45 * dpi,
                            );

                            let fg = if hovered { &white_b } else { &text_b };
                            let sub_fg = if hovered { &white_dim } else { &muted_b };
                            let disp = truncate_str(&net.ssid, 20);
                            canvas.draw_text(
                                &disp,
                                if net.connected { &bold_fmt } else { &lbl_fmt },
                                D2D_RECT_F { left: rc.left + s(40.0, dpi), top: rc.top, right: rc.right - s(86.0, dpi), bottom: rc.bottom },
                                fg,
                            );
                            if net.secured {
                                draw_padlock_icon(
                                    canvas,
                                    rc.right - s(76.0, dpi),
                                    cy,
                                    s(9.5, dpi),
                                    sub_fg,
                                    1.1 * dpi,
                                );
                            }
                            let right_txt = if net.connected {
                                if hovered { "Disconnect" } else { "Connected" }
                            } else if hovered {
                                "Connect"
                            } else {
                                ""
                            };
                            if !right_txt.is_empty() {
                                canvas.draw_text(
                                    right_txt,
                                    &sc_fmt,
                                    D2D_RECT_F { left: rc.right - s(74.0, dpi), top: rc.top, right: rc.right - s(9.0, dpi), bottom: rc.bottom },
                                    sub_fg,
                                );
                            }
                        }
                    }

                    if let Some(fbtn) = pz.footer_btn {
                        let d2 = fbtn.top - s(5.0, dpi);
                        unsafe {
                            canvas.rt.DrawLine(D2D_POINT_2F { x: l, y: d2 }, D2D_POINT_2F { x: r, y: d2 }, &sep_b, 1.0, None);
                        }
                        if st.hover_idx == 99 {
                            unsafe {
                                canvas.rt.FillRoundedRectangle(
                                    &D2D1_ROUNDED_RECT { rect: fbtn, radiusX: s(8.0, dpi), radiusY: s(8.0, dpi) },
                                    &accent_b,
                                );
                            }
                        }
                        canvas.draw_text(
                            "Scan for Networks",
                            &center_fmt,
                            fbtn,
                            if st.hover_idx == 99 { &white_b } else { &accent_b },
                        );
                    }
                }
            }

            PopupKind::BluetoothPopover => {
                // Header: Bluetooth + REAL interactive ON/OFF toggle switch
                canvas.draw_text(
                    "Bluetooth",
                    &bold_fmt,
                    D2D_RECT_F { left: l, top, right: r - s(50.0, dpi), bottom: top + s(24.0, dpi) },
                    &text_b,
                );
                draw_macos_switch(
                    canvas,
                    pz.switch_rc,
                    st.snapshot.bt_radio_on,
                    &accent_b,
                    &sep_b,
                    &white_b,
                );

                let d1 = top + s(34.0, dpi);
                unsafe {
                    canvas.rt.DrawLine(D2D_POINT_2F { x: l, y: d1 }, D2D_POINT_2F { x: r, y: d1 }, &sep_b, 1.0, None);
                }

                if !st.snapshot.bt_radio_on {
                    let msg = st
                        .status_banner
                        .as_deref()
                        .unwrap_or("Bluetooth is Off — toggle switch above");
                    canvas.draw_text(
                        msg,
                        &lbl_fmt,
                        D2D_RECT_F { left: l, top: d1 + s(8.0, dpi), right: r, bottom: d1 + s(36.0, dpi) },
                        &muted_b,
                    );
                } else {
                    let sec_lbl = st.status_banner.as_deref().unwrap_or("Devices");
                    canvas.draw_text(
                        sec_lbl,
                        &lbl_fmt,
                        D2D_RECT_F { left: l, top: d1 + s(3.0, dpi), right: r, bottom: d1 + s(21.0, dpi) },
                        &muted_b,
                    );

                    if st.bt_devices.is_empty() {
                        canvas.draw_text(
                            "No paired Bluetooth devices found",
                            &lbl_fmt,
                            D2D_RECT_F { left: l, top: d1 + s(26.0, dpi), right: r, bottom: d1 + s(56.0, dpi) },
                            &muted_b,
                        );
                    } else {
                        for (i, (dev, rc)) in st.bt_devices.iter().zip(pz.rows.iter()).enumerate() {
                            let hovered = st.hover_idx == (10 + i as i32);
                            if hovered {
                                unsafe {
                                    canvas.rt.FillRoundedRectangle(
                                        &D2D1_ROUNDED_RECT { rect: *rc, radiusX: s(9.0, dpi), radiusY: s(9.0, dpi) },
                                        &accent_b,
                                    );
                                }
                            }
                            let cy = (rc.top + rc.bottom) * 0.5;
                            let bx = rc.left + s(20.0, dpi);
                            let orb_b = if hovered {
                                &white_b
                            } else if dev.connected {
                                &accent_b
                            } else {
                                &soft_b
                            };
                            let icon_b = if hovered {
                                &accent_b
                            } else if dev.connected {
                                &white_b
                            } else {
                                &text_b
                            };
                            unsafe {
                                canvas.rt.FillEllipse(
                                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: bx, y: cy }, radiusX: s(13.0, dpi), radiusY: s(13.0, dpi) },
                                    orb_b,
                                );
                            }
                            match dev.kind {
                                BluetoothDeviceKind::Audio => {
                                    draw_headphones_icon(canvas, bx, cy, s(13.5, dpi), icon_b, 1.45 * dpi);
                                }
                                _ => {
                                    draw_bluetooth_rune(canvas, bx, cy, s(13.5, dpi), icon_b, 1.45 * dpi);
                                }
                            }

                            let fg = if hovered { &white_b } else { &text_b };
                            let sub_fg = if hovered { &white_dim } else { &muted_b };
                            let disp = truncate_str(&dev.name, 19);
                            canvas.draw_text(
                                &disp,
                                if dev.connected { &bold_fmt } else { &lbl_fmt },
                                D2D_RECT_F { left: rc.left + s(40.0, dpi), top: rc.top, right: rc.right - s(80.0, dpi), bottom: rc.bottom },
                                fg,
                            );
                            let st_txt = if dev.connected {
                                if hovered { "Disconnect" } else { "Connected" }
                            } else if hovered {
                                "Connect"
                            } else {
                                "Not Connected"
                            };
                            canvas.draw_text(
                                st_txt,
                                &sc_fmt,
                                D2D_RECT_F { left: rc.right - s(88.0, dpi), top: rc.top, right: rc.right - s(9.0, dpi), bottom: rc.bottom },
                                sub_fg,
                            );
                        }
                    }

                    if let Some(fbtn) = pz.footer_btn {
                        let d2 = fbtn.top - s(5.0, dpi);
                        unsafe {
                            canvas.rt.DrawLine(D2D_POINT_2F { x: l, y: d2 }, D2D_POINT_2F { x: r, y: d2 }, &sep_b, 1.0, None);
                        }
                        if st.hover_idx == 99 {
                            unsafe {
                                canvas.rt.FillRoundedRectangle(
                                    &D2D1_ROUNDED_RECT { rect: fbtn, radiusX: s(8.0, dpi), radiusY: s(8.0, dpi) },
                                    &accent_b,
                                );
                            }
                        }
                        canvas.draw_text(
                            "Refresh Devices",
                            &center_fmt,
                            fbtn,
                            if st.hover_idx == 99 { &white_b } else { &accent_b },
                        );
                    }
                }
            }

            PopupKind::BatteryPopover => {
                let pct = st.snapshot.battery_percent.unwrap_or(100);
                let pct_str = format!("{}%", pct);
                canvas.draw_text("Battery", &bold_fmt, D2D_RECT_F { left: l, top, right: r - s(64.0, dpi), bottom: top + s(22.0, dpi) }, &text_b);
                canvas.draw_text(&pct_str, &sc_fmt, D2D_RECT_F { left: r - s(86.0, dpi), top, right: r - s(28.0, dpi), bottom: top + s(22.0, dpi) }, &muted_b);
                draw_battery_capsule(
                    canvas,
                    r - s(24.0, dpi),
                    top + s(11.0, dpi),
                    pct,
                    st.snapshot.battery_charging,
                    &text_b,
                    &text_b,
                    &white_b,
                    dpi,
                );

                let src_lbl = if st.snapshot.battery_charging {
                    "Power Source: Power Adapter"
                } else {
                    "Power Source: Battery"
                };
                let state_lbl = if pct >= 99 && st.snapshot.battery_charging {
                    "Fully Charged"
                } else if st.snapshot.battery_charging {
                    "Charging"
                } else {
                    "Discharging"
                };
                canvas.draw_text(src_lbl, &lbl_fmt, D2D_RECT_F { left: l, top: top + s(28.0, dpi), right: r, bottom: top + s(46.0, dpi) }, &muted_b);
                canvas.draw_text(state_lbl, &lbl_fmt, D2D_RECT_F { left: l, top: top + s(46.0, dpi), right: r, bottom: top + s(64.0, dpi) }, &muted_b);

                let d1 = top + s(72.0, dpi);
                unsafe {
                    canvas.rt.DrawLine(D2D_POINT_2F { x: l, y: d1 }, D2D_POINT_2F { x: r, y: d1 }, &sep_b, 1.0, None);
                }
                let (ram_pct, ram_used, ram_total) = query_memory_usage();
                let mem_lbl = format!("Memory Load: {}% ({:.1}/{:.0} GB)", ram_pct, ram_used, ram_total);
                canvas.draw_text(
                    &mem_lbl,
                    &lbl_fmt,
                    D2D_RECT_F { left: l, top: d1 + s(7.0, dpi), right: r, bottom: d1 + s(30.0, dpi) },
                    &muted_b,
                );

                if let Some(fbtn) = pz.footer_btn {
                    let d2 = fbtn.top - s(6.0, dpi);
                    unsafe {
                        canvas.rt.DrawLine(D2D_POINT_2F { x: l, y: d2 }, D2D_POINT_2F { x: r, y: d2 }, &sep_b, 1.0, None);
                    }
                    if st.hover_idx == 99 {
                        unsafe {
                            canvas.rt.FillRoundedRectangle(
                                &D2D1_ROUNDED_RECT { rect: fbtn, radiusX: s(8.0, dpi), radiusY: s(8.0, dpi) },
                                &soft_b,
                            );
                        }
                    }
                    canvas.draw_text(
                        "Low Power Dim",
                        &lbl_fmt,
                        D2D_RECT_F { left: fbtn.left + s(10.0, dpi), top: fbtn.top, right: fbtn.right - s(52.0, dpi), bottom: fbtn.bottom },
                        &text_b,
                    );
                    let sw = D2D_RECT_F {
                        left: fbtn.right - s(46.0, dpi),
                        top: fbtn.top + s(4.5, dpi),
                        right: fbtn.right - s(8.0, dpi),
                        bottom: fbtn.bottom - s(4.5, dpi),
                    };
                    draw_macos_switch(canvas, sw, st.low_power_mode, &accent_b, &sep_b, &white_b);
                }
            }

            PopupKind::VolumePopover => {
                // Header: Sound + clickable Mute/Percent pill
                let vol_lbl = if st.snapshot.volume_muted {
                    "Muted".to_string()
                } else {
                    format!("{}%", st.snapshot.volume_pct)
                };
                canvas.draw_text(
                    "Sound",
                    &bold_fmt,
                    D2D_RECT_F { left: l, top, right: r - s(64.0, dpi), bottom: top + s(22.0, dpi) },
                    &text_b,
                );
                canvas.draw_text(
                    &vol_lbl,
                    &sc_fmt,
                    D2D_RECT_F { left: r - s(70.0, dpi), top, right: r, bottom: top + s(22.0, dpi) },
                    if st.snapshot.volume_muted { &danger_b } else { &muted_b },
                );

                // Left clickable Mute button + Tahoe 26 Pill Volume Slider + Right High-Speaker icon
                let mcx = (pz.mute_btn.left + pz.mute_btn.right) * 0.5;
                let mcy = (pz.mute_btn.top + pz.mute_btn.bottom) * 0.5;
                if st.hover_idx == 2 {
                    unsafe {
                        canvas.rt.FillEllipse(
                            &D2D1_ELLIPSE { point: D2D_POINT_2F { x: mcx, y: mcy }, radiusX: s(12.0, dpi), radiusY: s(12.0, dpi) },
                            &soft_b,
                        );
                    }
                }
                draw_speaker_icon(
                    canvas,
                    mcx,
                    mcy,
                    s(14.5, dpi),
                    if st.snapshot.volume_muted { 0 } else { 15 },
                    if st.snapshot.volume_muted { &danger_b } else { &text_b },
                    1.3 * dpi,
                );
                if st.snapshot.volume_muted {
                    draw_mute_slash(canvas, mcx, mcy, s(13.0, dpi), &danger_b, 1.45 * dpi);
                }

                let frac = if st.snapshot.volume_muted {
                    0.0
                } else {
                    st.snapshot.volume_pct.min(100) as f32 / 100.0
                };
                draw_tahoe_pill_slider(canvas, pz.slider_track, frac, is_dark, dpi, st.snapshot.volume_muted);

                draw_speaker_icon(
                    canvas,
                    r - s(10.0, dpi),
                    mcy,
                    s(14.5, dpi),
                    100,
                    &muted_b,
                    1.25 * dpi,
                );

                let d1 = pz.slider_track.bottom + s(12.0, dpi);
                unsafe {
                    canvas.rt.DrawLine(D2D_POINT_2F { x: l, y: d1 }, D2D_POINT_2F { x: r, y: d1 }, &sep_b, 1.0, None);
                }
                canvas.draw_text(
                    "Output",
                    &lbl_fmt,
                    D2D_RECT_F { left: l, top: d1 + s(4.0, dpi), right: r, bottom: d1 + s(23.0, dpi) },
                    &muted_b,
                );

                if st.audio_devices.is_empty() {
                    canvas.draw_text(
                        &st.snapshot.active_audio_device,
                        &lbl_fmt,
                        D2D_RECT_F { left: l, top: d1 + s(26.0, dpi), right: r, bottom: d1 + s(54.0, dpi) },
                        &text_b,
                    );
                } else {
                    for (i, (dev, rc)) in st.audio_devices.iter().zip(pz.rows.iter()).enumerate() {
                        let hovered = st.hover_idx == (10 + i as i32);
                        if hovered {
                            unsafe {
                                canvas.rt.FillRoundedRectangle(
                                    &D2D1_ROUNDED_RECT { rect: *rc, radiusX: s(9.0, dpi), radiusY: s(9.0, dpi) },
                                    &accent_b,
                                );
                            }
                        }
                        let cy = (rc.top + rc.bottom) * 0.5;
                        let bx = rc.left + s(19.0, dpi);
                        let orb_b = if hovered {
                            &white_b
                        } else if dev.is_default {
                            &accent_b
                        } else {
                            &soft_b
                        };
                        let icon_b = if hovered {
                            &accent_b
                        } else if dev.is_default {
                            &white_b
                        } else {
                            &text_b
                        };
                        unsafe {
                            canvas.rt.FillEllipse(
                                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: bx, y: cy }, radiusX: s(12.0, dpi), radiusY: s(12.0, dpi) },
                                orb_b,
                            );
                        }
                        match dev.kind {
                            AudioDeviceKind::Headphones => {
                                draw_headphones_icon(canvas, bx, cy, s(12.5, dpi), icon_b, 1.35 * dpi);
                            }
                            AudioDeviceKind::Bluetooth => {
                                draw_bluetooth_rune(canvas, bx, cy, s(12.5, dpi), icon_b, 1.35 * dpi);
                            }
                            _ => {
                                draw_speaker_icon(canvas, bx, cy, s(12.5, dpi), 80, icon_b, 1.2 * dpi);
                            }
                        }

                        let fg = if hovered { &white_b } else { &text_b };
                        let disp = truncate_str(&dev.name, 26);
                        canvas.draw_text(
                            &disp,
                            if dev.is_default { &bold_fmt } else { &lbl_fmt },
                            D2D_RECT_F { left: rc.left + s(38.0, dpi), top: rc.top, right: rc.right - s(28.0, dpi), bottom: rc.bottom },
                            fg,
                        );
                        if dev.is_default {
                            let cx = rc.right - s(16.0, dpi);
                            let chk_b = if hovered { &white_b } else { &accent_b };
                            unsafe {
                                canvas.rt.DrawLine(
                                    D2D_POINT_2F { x: cx - s(3.2, dpi), y: cy },
                                    D2D_POINT_2F { x: cx - s(0.8, dpi), y: cy + s(2.6, dpi) },
                                    chk_b,
                                    1.7 * dpi,
                                    None,
                                );
                                canvas.rt.DrawLine(
                                    D2D_POINT_2F { x: cx - s(0.8, dpi), y: cy + s(2.6, dpi) },
                                    D2D_POINT_2F { x: cx + s(3.8, dpi), y: cy - s(2.8, dpi) },
                                    chk_b,
                                    1.7 * dpi,
                                    None,
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y + slide_y, alpha_u8);
}

fn execute_menu_cmd(cmd: u32, st: &MenuPopupState) {
    match cmd {
        1 => dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0),
        2 => dispatch_host_action(HOST_ACTION_OPEN_TRAY_MANAGER, 0),
        3 => dispatch_host_action(HOST_ACTION_OPEN_SPOTLIGHT, 0),
        4 => dispatch_host_action(HOST_ACTION_OPEN_ABOUT_MAC, 0),
        5 => dispatch_host_action(HOST_ACTION_OPEN_LAUNCHPAD, 0),
        6 => dispatch_host_action(HOST_ACTION_OPEN_MISSION_CONTROL, 0),
        7 => dispatch_host_action(HOST_ACTION_TOGGLE_STAGE_MANAGER, 0),
        8 => dispatch_host_action(HOST_ACTION_OPEN_APP_SWITCHER, 0),
        10 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_CLEAR),
        11 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_TINTED),
        12 => dispatch_host_action(HOST_ACTION_SET_PRESET, PRESET_MIDNIGHT),
        14 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_DEFAULT),
        15 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_DARK),
        16 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_CLEAR),
        17 => dispatch_host_action(HOST_ACTION_SET_ICON_STYLE, ICON_STYLE_TINTED),
        18 => dispatch_host_action(HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT, 0),
        19 => dispatch_host_action(HOST_ACTION_SET_CC_STYLE, CC_STYLE_MACOS),
        39 => dispatch_host_action(HOST_ACTION_SET_CC_STYLE, CC_STYLE_TAHOE_MODULAR),
        20 => open_shell_target("ms-settings:"),
        21 => open_shell_target("taskmgr.exe"),
        22 => open_shell_target("ms-settings:network-wifi"),
        23 => open_shell_target("ms-settings:personalization"),
        24 => open_shell_target("ms-settings:clipboard"),
        25 => open_shell_target("explorer.exe"),
        26 => open_shell_target("wt.exe"),
        27 => open_shell_target("shell:Downloads"),
        28 => open_shell_target("shell:Desktop"),
        29 => open_shell_target("shell:Personal"),
        30 => dispatch_host_action(HOST_ACTION_RESTORE_SHELL, 0),
        31 => dispatch_host_action(HOST_ACTION_QUIT_APP, 0),
        32 => open_shell_target("ms-windows-store:"),
        33 => lock_workstation(),
        34 => open_shell_target("ms-settings:powersleep"),
        35 => {
            if st.snapshot.active_hwnd != 0 {
                let h = HWND(st.snapshot.active_hwnd as *mut _);
                unsafe {
                    if IsWindow(h).as_bool() {
                        let _ = ShowWindow(h, SW_MINIMIZE);
                    }
                }
            }
        }
        36 => {
            if st.snapshot.active_hwnd != 0 {
                let h = HWND(st.snapshot.active_hwnd as *mut _);
                unsafe {
                    if IsWindow(h).as_bool() {
                        let _ = PostMessageW(h, WM_CLOSE, WPARAM(0), LPARAM(0));
                    }
                }
            }
        }
        40 => tile_foreground_window(TILE_LEFT, st.config.enable_menubar != 0, st.config.enable_dock != 0),
        41 => tile_foreground_window(TILE_RIGHT, st.config.enable_menubar != 0, st.config.enable_dock != 0),
        42 => tile_foreground_window(TILE_CENTER, st.config.enable_menubar != 0, st.config.enable_dock != 0),
        43 => tile_foreground_window(TILE_FILL, st.config.enable_menubar != 0, st.config.enable_dock != 0),
        _ => {}
    }
}

fn update_volume_from_x(st: &mut MenuPopupState, x: f32) {
    let pz = compute_popover_zones(st);
    let track = pz.slider_track;
    let pad = s(12.0, st.dpi);
    let frac = ((x - (track.left + pad)) / (track.right - track.left - pad * 2.0).max(1.0))
        .clamp(0.0, 1.0);
    let pct = (frac * 100.0).round() as u32;
    if pct != st.snapshot.volume_pct || st.snapshot.volume_muted {
        st.snapshot.volume_pct = pct;
        st.snapshot.volume_muted = pct == 0;
        set_master_volume_pct(pct);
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
            } else if wparam.0 == TIMER_LIVE_REFRESH {
                let _ = KillTimer(hwnd, TIMER_LIVE_REFRESH);
                st.status_banner = None;
                refresh_live_popover_data(st);
                resize_and_rerender_popover(hwnd, st);
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE
                && st.anim_start.elapsed().as_millis() > 260
            {
                st.dragging_volume = false;
                let _ = ReleaseCapture();
                let _ = KillTimer(hwnd, TIMER_MENU_ANIM);
                let _ = KillTimer(hwnd, TIMER_LIVE_REFRESH);
                let _ = ShowWindow(hwnd, SW_HIDE);
                st.menu_slot_id = -1;
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 as u16 == VK_ESCAPE.0 {
                let _ = KillTimer(hwnd, TIMER_MENU_ANIM);
                let _ = KillTimer(hwnd, TIMER_LIVE_REFRESH);
                let _ = ShowWindow(hwnd, SW_HIDE);
                st.menu_slot_id = -1;
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            if st.kind == PopupKind::VolumePopover {
                let delta = ((wparam.0 >> 16) & 0xFFFF) as i16;
                let cur = st.snapshot.volume_pct as i32;
                let next = (cur + if delta > 0 { 4 } else { -4 }).clamp(0, 100) as u32;
                st.snapshot.volume_pct = next;
                st.snapshot.volume_muted = next == 0;
                set_master_volume_pct(next);
                render_popup(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            if st.dragging_volume && st.kind == PopupKind::VolumePopover {
                update_volume_from_x(st, x);
                render_popup(hwnd, st, 1.0);
                return LRESULT(0);
            }
            let hz = match st.kind {
                PopupKind::Menu => {
                    let rects = compute_item_rects(st);
                    rects.iter().position(|r| hit(r, x, y)).map(|i| i as i32).unwrap_or(-1)
                }
                _ => {
                    let pz = compute_popover_zones(st);
                    if st.kind == PopupKind::VolumePopover && hit(&pz.mute_btn, x, y) {
                        2
                    } else if let Some(ri) = pz.rows.iter().position(|r| hit(r, x, y)) {
                        10 + ri as i32
                    } else if pz.footer_btn.as_ref().is_some_and(|r| hit(r, x, y)) {
                        99
                    } else if hit(&pz.switch_rc, x, y) {
                        1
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
            let pz = compute_popover_zones(st);

            match st.kind {
                PopupKind::Menu => {
                    let rects = compute_item_rects(st);
                    if let Some(idx) = rects.iter().position(|r| hit(r, x, y)) {
                        let cmd = st.items[idx].id;
                        let _ = KillTimer(hwnd, TIMER_MENU_ANIM);
                        let _ = ShowWindow(hwnd, SW_HIDE);
                        st.menu_slot_id = -1;
                        execute_menu_cmd(cmd, st);
                    }
                }
                PopupKind::WifiPopover => {
                    let sw_exp = D2D_RECT_F {
                        left: pz.switch_rc.left - s(8.0, st.dpi),
                        top: pz.switch_rc.top - s(6.0, st.dpi),
                        right: pz.switch_rc.right + s(8.0, st.dpi),
                        bottom: pz.switch_rc.bottom + s(6.0, st.dpi),
                    };
                    if hit(&sw_exp, x, y) {
                        // REAL in-place Windows Wi-Fi Radio ON/OFF toggle!
                        let target = !st.snapshot.wifi_radio_on;
                        st.snapshot.wifi_radio_on = target;
                        st.status_banner = Some(if target {
                            "Turning Wi-Fi On…".into()
                        } else {
                            "Turning Wi-Fi Off…".into()
                        });
                        if !target {
                            st.snapshot.wifi_connected = false;
                            st.wifi_networks.clear();
                        }
                        resize_and_rerender_popover(hwnd, st);
                        std::thread::spawn(move || {
                            let _ = set_wifi_radio(target);
                        });
                        let _ = SetTimer(hwnd, TIMER_LIVE_REFRESH, 1100, None);
                    } else if let Some(ri) = pz.rows.iter().position(|r| hit(r, x, y)) {
                        if let Some(net) = st.wifi_networks.get(ri).cloned() {
                            if net.connected {
                                st.status_banner = Some(format!("Disconnecting {}…", net.ssid));
                                render_popup(hwnd, st, 1.0);
                                std::thread::spawn(|| {
                                    let _ = disconnect_wifi_network();
                                });
                            } else {
                                let name = if !net.profile_name.is_empty() {
                                    net.profile_name.clone()
                                } else {
                                    net.ssid.clone()
                                };
                                let has_prof = net.has_profile;
                                st.status_banner = Some(format!("Connecting to {}…", net.ssid));
                                render_popup(hwnd, st, 1.0);
                                std::thread::spawn(move || {
                                    let _ = connect_wifi_network(&name, has_prof);
                                });
                            }
                            let _ = SetTimer(hwnd, TIMER_LIVE_REFRESH, 1400, None);
                        }
                    } else if pz.footer_btn.as_ref().is_some_and(|r| hit(r, x, y)) {
                        st.status_banner = Some("Scanning networks…".into());
                        render_popup(hwnd, st, 1.0);
                        std::thread::spawn(|| {
                            let _ = trigger_wifi_scan();
                        });
                        let _ = SetTimer(hwnd, TIMER_LIVE_REFRESH, 1200, None);
                    }
                }
                PopupKind::BluetoothPopover => {
                    let sw_exp = D2D_RECT_F {
                        left: pz.switch_rc.left - s(8.0, st.dpi),
                        top: pz.switch_rc.top - s(6.0, st.dpi),
                        right: pz.switch_rc.right + s(8.0, st.dpi),
                        bottom: pz.switch_rc.bottom + s(6.0, st.dpi),
                    };
                    if hit(&sw_exp, x, y) {
                        // REAL in-place Windows Bluetooth Radio ON/OFF toggle!
                        let target = !st.snapshot.bt_radio_on;
                        st.snapshot.bt_radio_on = target;
                        st.status_banner = Some(if target {
                            "Turning Bluetooth On…".into()
                        } else {
                            "Turning Bluetooth Off…".into()
                        });
                        if !target {
                            st.bt_devices.clear();
                            st.snapshot.bt_connected_count = 0;
                        }
                        resize_and_rerender_popover(hwnd, st);
                        std::thread::spawn(move || {
                            let _ = set_bluetooth_radio(target);
                        });
                        let _ = SetTimer(hwnd, TIMER_LIVE_REFRESH, 1100, None);
                    } else if let Some(ri) = pz.rows.iter().position(|r| hit(r, x, y)) {
                        if let Some(dev) = st.bt_devices.get(ri).cloned() {
                            let target_conn = !dev.connected;
                            let addr = dev.address;
                            st.status_banner = Some(if target_conn {
                                format!("Connecting {}…", truncate_str(&dev.name, 16))
                            } else {
                                format!("Disconnecting {}…", truncate_str(&dev.name, 16))
                            });
                            render_popup(hwnd, st, 1.0);
                            std::thread::spawn(move || {
                                let _ = set_bluetooth_device_connected(addr, target_conn);
                            });
                            let _ = SetTimer(hwnd, TIMER_LIVE_REFRESH, 1500, None);
                        }
                    } else if pz.footer_btn.as_ref().is_some_and(|r| hit(r, x, y)) {
                        st.status_banner = Some("Refreshing devices…".into());
                        render_popup(hwnd, st, 1.0);
                        let _ = SetTimer(hwnd, TIMER_LIVE_REFRESH, 300, None);
                    }
                }
                PopupKind::BatteryPopover => {
                    if pz.footer_btn.as_ref().is_some_and(|r| hit(r, x, y)) {
                        st.low_power_mode = !st.low_power_mode;
                        let target_bright = if st.low_power_mode { 45 } else { 90 };
                        st.snapshot.brightness_pct = target_bright;
                        let _ = set_display_brightness_pct(target_bright);
                        dispatch_host_action(HOST_ACTION_SET_BRIGHTNESS, target_bright);
                        render_popup(hwnd, st, 1.0);
                    }
                }
                PopupKind::VolumePopover => {
                    let slider_exp = D2D_RECT_F {
                        left: pz.slider_track.left - s(4.0, st.dpi),
                        top: pz.slider_track.top - s(6.0, st.dpi),
                        right: pz.slider_track.right + s(4.0, st.dpi),
                        bottom: pz.slider_track.bottom + s(6.0, st.dpi),
                    };
                    if hit(&pz.mute_btn, x, y) {
                        let now_muted = toggle_master_mute();
                        st.snapshot.volume_muted = now_muted;
                        render_popup(hwnd, st, 1.0);
                    } else if hit(&slider_exp, x, y) {
                        st.dragging_volume = true;
                        let _ = SetCapture(hwnd);
                        update_volume_from_x(st, x);
                        render_popup(hwnd, st, 1.0);
                    } else if let Some(ri) = pz.rows.iter().position(|r| hit(r, x, y)) {
                        // REAL in-place Windows Audio Output Device switching!
                        if let Some(dev) = st.audio_devices.get(ri).cloned() {
                            let _ = set_default_audio_output_device(&dev.id);
                            for d in &mut st.audio_devices {
                                d.is_default = d.id == dev.id;
                            }
                            st.snapshot.active_audio_device = dev.name;
                            if let Some(v) = get_master_volume_pct() {
                                st.snapshot.volume_pct = v;
                            }
                            st.snapshot.volume_muted = is_master_muted();
                            render_popup(hwnd, st, 1.0);
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if st.dragging_volume {
                st.dragging_volume = false;
                let _ = ReleaseCapture();
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
