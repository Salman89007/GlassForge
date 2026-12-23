use std::sync::OnceLock;
use std::time::Instant;

use glassforge_common::graphics::{capture_blurred_desktop_bgra, GlassCanvas};
use glassforge_common::icons::{
    draw_airdrop_waves, draw_bluetooth_rune, draw_headphones_icon, draw_moon_icon,
    draw_mute_slash, draw_padlock_icon, draw_screen_mirror_icon, draw_speaker_icon,
    draw_stage_manager_icon, draw_sun_icon, draw_tahoe_pill_slider, draw_wifi_signal,
};
use glassforge_common::system::{
    connect_wifi_network, disconnect_wifi_network, get_master_volume_pct, get_radio_states,
    is_master_muted, query_audio_output_devices, query_bluetooth_devices, query_wifi_networks,
    query_wifi_ssid, send_media_next, send_media_play_pause, send_media_prev,
    set_bluetooth_device_connected, set_bluetooth_radio, set_default_audio_output_device,
    set_display_brightness_pct, set_master_volume_pct, set_wifi_radio, toggle_master_mute,
    trigger_wifi_scan, AudioDeviceKind, AudioOutputDevice, BluetoothDeviceInfo,
    BluetoothDeviceKind, WifiNetworkInfo,
};
use glassforge_common::{
    GlassConfig, CC_STYLE_TAHOE_MODULAR, HOST_ACTION_CYCLE_ICON_STYLE, HOST_ACTION_CYCLE_PRESET,
    HOST_ACTION_OPEN_SPOTLIGHT, HOST_ACTION_OPEN_STUDIO, HOST_ACTION_SET_BRIGHTNESS,
    HOST_ACTION_SET_VOLUME, HOST_ACTION_TOGGLE_FOCUS, HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT,
    HOST_ACTION_TOGGLE_STAGE_MANAGER, HOST_ACTION_TOGGLE_THEME, HOST_ACTION_TOGGLE_WINDOWS,
    ICON_STYLE_CLEAR, ICON_STYLE_DARK, ICON_STYLE_TINTED,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F,
};
use windows::Win32::Graphics::Direct2D::{D2D1_ELLIPSE, D2D1_ROUNDED_RECT};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TEXT_ALIGNMENT_TRAILING,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture, VK_ESCAPE};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, IsWindowVisible, KillTimer,
    LoadCursorW, RegisterClassW, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HWND_TOPMOST, IDC_ARROW, SWP_NOACTIVATE, SW_HIDE,
    SW_SHOW, WA_INACTIVE, WM_ACTIVATE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::dispatch_host_action;
use crate::system_info::SystemSnapshot;

const CC_CLASS: PCWSTR = w!("GlassForgeControlCenterWnd");
const TIMER_CC_ANIM: usize = 301;
const TIMER_CC_REFRESH: usize = 302;
static CLASS_REG: OnceLock<()> = OnceLock::new();

#[derive(Clone, Copy, PartialEq, Eq)]
enum DragSlider {
    None,
    Display,
    Sound,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubPage {
    Main,
    Wifi,
    Bluetooth,
    SoundOutput,
}

struct ControlCenterState {
    config: GlassConfig,
    snapshot: SystemSnapshot,
    dpi_scale: f32,
    canvas: Option<GlassCanvas>,
    backdrop: Option<(u32, u32, Vec<u8>)>,
    screen_x: i32,
    screen_y: i32,
    win_w: i32,
    win_h: i32,
    hover_zone: i32,
    dragging: DragSlider,
    sub_page: SubPage,
    media_playing: bool,
    wifi_networks: Vec<WifiNetworkInfo>,
    bt_devices: Vec<BluetoothDeviceInfo>,
    audio_devices: Vec<AudioOutputDevice>,
    status_banner: Option<String>,
    anim_start: Instant,
}

fn s(v: f32, dpi: f32) -> f32 {
    (v * dpi).round()
}

fn truncate_cc(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        t.push('…');
        t
    }
}

pub struct ControlCenterWindow {
    pub hwnd: HWND,
    state_ptr: *mut ControlCenterState,
}

impl ControlCenterWindow {
    pub fn new(config: GlassConfig, snapshot: SystemSnapshot, dpi_scale: f32) -> Option<Self> {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).ok()?.into();
            CLASS_REG.get_or_init(|| {
                let wc = WNDCLASSW {
                    style: CS_HREDRAW | CS_VREDRAW,
                    lpfnWndProc: Some(cc_wnd_proc),
                    hInstance: hinst,
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: CC_CLASS,
                    ..Default::default()
                };
                let _ = RegisterClassW(&wc);
            });

            let w = s(352.0, dpi_scale) as i32;
            let h = s(456.0, dpi_scale) as i32;

            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                CC_CLASS,
                w!("GlassForge Control Center"),
                WS_POPUP,
                0,
                0,
                w,
                h,
                None,
                None,
                hinst,
                None,
            )
            .ok()?;

            let boxed = Box::new(ControlCenterState {
                config,
                snapshot,
                dpi_scale,
                canvas: GlassCanvas::new().ok(),
                backdrop: None,
                screen_x: 0,
                screen_y: 0,
                win_w: w,
                win_h: h,
                hover_zone: -1,
                dragging: DragSlider::None,
                sub_page: SubPage::Main,
                media_playing: false,
                wifi_networks: Vec::new(),
                bt_devices: Vec::new(),
                audio_devices: Vec::new(),
                status_banner: None,
                anim_start: Instant::now(),
            });
            let state_ptr = Box::into_raw(boxed);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

            Some(Self { hwnd, state_ptr })
        }
    }

    pub fn toggle(&self, right_edge_x: i32, top_y: i32) {
        unsafe {
            if IsWindowVisible(self.hwnd).as_bool() {
                self.hide();
            } else {
                let st = &mut *self.state_ptr;
                let dpi = st.dpi_scale;
                let w = s(352.0, dpi) as i32;
                let h = if st.config.control_center_style == CC_STYLE_TAHOE_MODULAR {
                    s(452.0, dpi) as i32
                } else {
                    s(456.0, dpi) as i32
                };
                let x = (right_edge_x - w - s(8.0, dpi) as i32).max(4);
                let y = top_y + s(3.0, dpi) as i32;
                st.screen_x = x;
                st.screen_y = y;
                st.win_w = w;
                st.win_h = h;
                st.hover_zone = -1;
                st.dragging = DragSlider::None;
                st.sub_page = SubPage::Main;
                st.status_banner = None;

                // Refresh live radio & audio states immediately on open
                let radios = get_radio_states();
                if radios.wifi_available {
                    st.snapshot.wifi_available = true;
                    st.snapshot.wifi_radio_on = radios.wifi_on;
                }
                if radios.bluetooth_available {
                    st.snapshot.bt_available = true;
                    st.snapshot.bt_radio_on = radios.bluetooth_on;
                }
                if let Some(v) = get_master_volume_pct() {
                    st.snapshot.volume_pct = v;
                }
                st.snapshot.volume_muted = is_master_muted();

                st.backdrop = capture_blurred_desktop_bgra(
                    x,
                    y,
                    w,
                    h,
                    st.config.blur_sigma.max(26),
                    1.18,
                );
                st.anim_start = Instant::now();

                let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE);
                paint_control_center(self.hwnd, st, 0.10);
                let _ = ShowWindow(self.hwnd, SW_SHOW);
                glassforge_common::system::force_foreground_window(self.hwnd);
                let _ = SetTimer(self.hwnd, TIMER_CC_ANIM, 16, None);
            }
        }
    }

    pub fn update(&self, config: GlassConfig, snapshot: SystemSnapshot) {
        unsafe {
            if !self.state_ptr.is_null() {
                let st = &mut *self.state_ptr;
                st.config = config;
                if st.dragging == DragSlider::None && st.status_banner.is_none() {
                    st.snapshot = snapshot;
                }
                if IsWindowVisible(self.hwnd).as_bool() {
                    paint_control_center(self.hwnd, st, 1.0);
                }
            }
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_CC_ANIM);
            let _ = KillTimer(self.hwnd, TIMER_CC_REFRESH);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for ControlCenterWindow {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_invalid() {
                let _ = KillTimer(self.hwnd, TIMER_CC_ANIM);
                let _ = KillTimer(self.hwnd, TIMER_CC_REFRESH);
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

fn refresh_subpage_data(st: &mut ControlCenterState) {
    let radios = get_radio_states();
    if radios.wifi_available {
        st.snapshot.wifi_available = true;
        st.snapshot.wifi_radio_on = radios.wifi_on;
    }
    if radios.bluetooth_available {
        st.snapshot.bt_available = true;
        st.snapshot.bt_radio_on = radios.bluetooth_on;
    }
    match st.sub_page {
        SubPage::Wifi => {
            if st.snapshot.wifi_radio_on {
                let mut nets = query_wifi_networks();
                nets.truncate(6);
                if let Some(c) = nets.iter().find(|n| n.connected) {
                    st.snapshot.wifi_connected = true;
                    st.snapshot.wifi_ssid = c.ssid.clone();
                } else if let Some(ssid) = query_wifi_ssid() {
                    st.snapshot.wifi_connected = true;
                    st.snapshot.wifi_ssid = ssid;
                } else {
                    st.snapshot.wifi_connected = false;
                    st.snapshot.wifi_ssid = "Not Connected".into();
                }
                st.wifi_networks = nets;
            } else {
                st.snapshot.wifi_connected = false;
                st.snapshot.wifi_ssid = "Off".into();
                st.wifi_networks.clear();
            }
        }
        SubPage::Bluetooth => {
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
        SubPage::SoundOutput => {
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
        SubPage::Main => {
            if st.snapshot.wifi_radio_on {
                if let Some(ssid) = query_wifi_ssid() {
                    st.snapshot.wifi_connected = true;
                    st.snapshot.wifi_ssid = ssid;
                }
            } else {
                st.snapshot.wifi_connected = false;
                st.snapshot.wifi_ssid = "Off".into();
            }
            if let Some(v) = get_master_volume_pct() {
                st.snapshot.volume_pct = v;
            }
            st.snapshot.volume_muted = is_master_muted();
        }
    }
}

// ============================================================================
// SUB-PAGE ZONES (Shared across Classic & Tahoe Modular!)
// ============================================================================
struct SubPageZones {
    outer: D2D_RECT_F,
    back_btn: D2D_RECT_F,
    toggle_sw: D2D_RECT_F,
    rows: Vec<D2D_RECT_F>,
    footer_btn: D2D_RECT_F,
    sound_mute: D2D_RECT_F,
    sound_track: D2D_RECT_F,
}

fn compute_subpage_zones(wf: f32, hf: f32, dpi: f32, row_count: usize, has_slider: bool) -> SubPageZones {
    let margin = s(12.0, dpi);
    let outer = D2D_RECT_F {
        left: margin,
        top: margin,
        right: wf - margin,
        bottom: hf - margin,
    };
    let pad = s(14.0, dpi);
    let il = outer.left + pad;
    let ir = outer.right - pad;
    let back_btn = D2D_RECT_F {
        left: il,
        top: outer.top + s(11.0, dpi),
        right: il + s(124.0, dpi),
        bottom: outer.top + s(35.0, dpi),
    };
    let hdr_y = back_btn.bottom + s(8.0, dpi);
    let toggle_sw = D2D_RECT_F {
        left: ir - s(40.0, dpi),
        top: hdr_y + s(2.0, dpi),
        right: ir,
        bottom: hdr_y + s(24.0, dpi),
    };
    let sound_mute = D2D_RECT_F {
        left: il,
        top: hdr_y + s(32.0, dpi),
        right: il + s(24.0, dpi),
        bottom: hdr_y + s(56.0, dpi),
    };
    let sound_track = D2D_RECT_F {
        left: il + s(28.0, dpi),
        top: hdr_y + s(32.0, dpi),
        right: ir - s(24.0, dpi),
        bottom: hdr_y + s(56.0, dpi),
    };

    let list_start = if has_slider {
        hdr_y + s(90.0, dpi)
    } else {
        hdr_y + s(60.0, dpi)
    };
    let mut rows = Vec::with_capacity(row_count);
    for i in 0..row_count.min(6) {
        let ry = list_start + i as f32 * s(44.0, dpi);
        rows.push(D2D_RECT_F {
            left: outer.left + s(12.0, dpi),
            top: ry,
            right: outer.right - s(12.0, dpi),
            bottom: ry + s(38.0, dpi),
        });
    }
    let footer_btn = D2D_RECT_F {
        left: il,
        top: outer.bottom - pad - s(34.0, dpi),
        right: ir,
        bottom: outer.bottom - pad,
    };
    SubPageZones {
        outer,
        back_btn,
        toggle_sw,
        rows,
        footer_btn,
        sound_mute,
        sound_track,
    }
}

// ============================================================================
// LAYOUT 1: AUTHENTIC macOS CLASSIC CONTROL CENTER
// ============================================================================
struct MacCcZones {
    outer: D2D_RECT_F,
    conn_card: D2D_RECT_F,
    row_wifi: D2D_RECT_F,
    orb_wifi: D2D_RECT_F,
    row_bt: D2D_RECT_F,
    orb_bt: D2D_RECT_F,
    row_airdrop: D2D_RECT_F,
    focus_card: D2D_RECT_F,
    stage_card: D2D_RECT_F,
    mirror_card: D2D_RECT_F,
    display_card: D2D_RECT_F,
    display_track: D2D_RECT_F,
    sound_card: D2D_RECT_F,
    sound_mute_btn: D2D_RECT_F,
    sound_track: D2D_RECT_F,
    sound_out_btn: D2D_RECT_F,
    media_card: D2D_RECT_F,
    media_prev: D2D_RECT_F,
    media_play: D2D_RECT_F,
    media_next: D2D_RECT_F,
}

fn compute_mac_zones(wf: f32, hf: f32, dpi: f32) -> MacCcZones {
    let margin = s(12.0, dpi);
    let outer = D2D_RECT_F {
        left: margin,
        top: margin,
        right: wf - margin,
        bottom: hf - margin,
    };
    let pad = s(12.0, dpi);
    let gap = s(10.0, dpi);
    let il = outer.left + pad;
    let ir = outer.right - pad;
    let iw = ir - il;
    let col_w = (iw - gap) * 0.5;

    let top_y = outer.top + pad;
    let top_h = s(148.0, dpi);
    let conn_card = D2D_RECT_F {
        left: il,
        top: top_y,
        right: il + col_w,
        bottom: top_y + top_h,
    };
    let row_h = (top_h - s(12.0, dpi)) / 3.0;
    let row_wifi = D2D_RECT_F {
        left: conn_card.left + s(6.0, dpi),
        top: conn_card.top + s(6.0, dpi),
        right: conn_card.right - s(6.0, dpi),
        bottom: conn_card.top + s(6.0, dpi) + row_h,
    };
    let orb_wifi = D2D_RECT_F {
        left: row_wifi.left + s(3.0, dpi),
        top: row_wifi.top + s(3.0, dpi),
        right: row_wifi.left + s(35.0, dpi),
        bottom: row_wifi.bottom - s(3.0, dpi),
    };
    let row_bt = D2D_RECT_F {
        left: row_wifi.left,
        top: row_wifi.bottom,
        right: row_wifi.right,
        bottom: row_wifi.bottom + row_h,
    };
    let orb_bt = D2D_RECT_F {
        left: row_bt.left + s(3.0, dpi),
        top: row_bt.top + s(3.0, dpi),
        right: row_bt.left + s(35.0, dpi),
        bottom: row_bt.bottom - s(3.0, dpi),
    };
    let row_airdrop = D2D_RECT_F {
        left: row_wifi.left,
        top: row_bt.bottom,
        right: row_wifi.right,
        bottom: conn_card.bottom - s(6.0, dpi),
    };

    let rl = il + col_w + gap;
    let focus_h = s(60.0, dpi);
    let focus_card = D2D_RECT_F {
        left: rl,
        top: top_y,
        right: ir,
        bottom: top_y + focus_h,
    };
    let sq_top = focus_card.bottom + gap;
    let sq_w = (col_w - gap) * 0.5;
    let stage_card = D2D_RECT_F {
        left: rl,
        top: sq_top,
        right: rl + sq_w,
        bottom: conn_card.bottom,
    };
    let mirror_card = D2D_RECT_F {
        left: stage_card.right + gap,
        top: sq_top,
        right: ir,
        bottom: conn_card.bottom,
    };

    let y_disp = conn_card.bottom + gap;
    let s_card_h = s(68.0, dpi);
    let display_card = D2D_RECT_F {
        left: il,
        top: y_disp,
        right: ir,
        bottom: y_disp + s_card_h,
    };
    let display_track = D2D_RECT_F {
        left: display_card.left + s(36.0, dpi),
        top: display_card.top + s(33.0, dpi),
        right: display_card.right - s(14.0, dpi),
        bottom: display_card.top + s(57.0, dpi),
    };

    let y_snd = display_card.bottom + gap;
    let sound_card = D2D_RECT_F {
        left: il,
        top: y_snd,
        right: ir,
        bottom: y_snd + s_card_h,
    };
    let out_d = s(24.0, dpi);
    let sound_out_btn = D2D_RECT_F {
        left: sound_card.right - s(12.0, dpi) - out_d,
        top: sound_card.top + s(33.0, dpi),
        right: sound_card.right - s(12.0, dpi),
        bottom: sound_card.top + s(33.0, dpi) + out_d,
    };
    let sound_mute_btn = D2D_RECT_F {
        left: sound_card.left + s(10.0, dpi),
        top: sound_card.top + s(33.0, dpi),
        right: sound_card.left + s(34.0, dpi),
        bottom: sound_card.top + s(57.0, dpi),
    };
    let sound_track = D2D_RECT_F {
        left: sound_mute_btn.right + s(4.0, dpi),
        top: sound_card.top + s(33.0, dpi),
        right: sound_out_btn.left - s(8.0, dpi),
        bottom: sound_card.top + s(57.0, dpi),
    };

    let y_med = sound_card.bottom + gap;
    let media_card = D2D_RECT_F {
        left: il,
        top: y_med,
        right: ir,
        bottom: (y_med + s(66.0, dpi)).min(outer.bottom - pad),
    };
    let media_next = D2D_RECT_F {
        left: media_card.right - s(34.0, dpi),
        top: media_card.top + s(15.0, dpi),
        right: media_card.right - s(8.0, dpi),
        bottom: media_card.bottom - s(15.0, dpi),
    };
    let media_play = D2D_RECT_F {
        left: media_next.left - s(30.0, dpi),
        top: media_card.top + s(15.0, dpi),
        right: media_next.left - s(4.0, dpi),
        bottom: media_card.bottom - s(15.0, dpi),
    };
    let media_prev = D2D_RECT_F {
        left: media_play.left - s(30.0, dpi),
        top: media_card.top + s(15.0, dpi),
        right: media_play.left - s(4.0, dpi),
        bottom: media_card.bottom - s(15.0, dpi),
    };

    MacCcZones {
        outer,
        conn_card,
        row_wifi,
        orb_wifi,
        row_bt,
        orb_bt,
        row_airdrop,
        focus_card,
        stage_card,
        mirror_card,
        display_card,
        display_track,
        sound_card,
        sound_mute_btn,
        sound_track,
        sound_out_btn,
        media_card,
        media_prev,
        media_play,
        media_next,
    }
}

// ============================================================================
// LAYOUT 2: AUTHENTIC macOS 26 TAHOE MODULAR CONTROL CENTER (`frame_11m35s.png`)
// ============================================================================
struct TahoeCcZones {
    wifi_pill: D2D_RECT_F,
    wifi_orb: D2D_RECT_F,
    btn_bt: D2D_RECT_F,
    btn_airdrop: D2D_RECT_F,
    media_card: D2D_RECT_F,
    media_prev: D2D_RECT_F,
    media_play: D2D_RECT_F,
    media_next: D2D_RECT_F,
    focus_pill: D2D_RECT_F,
    btn_stage: D2D_RECT_F,
    btn_menubar_style: D2D_RECT_F,
    display_card: D2D_RECT_F,
    display_track: D2D_RECT_F,
    sound_card: D2D_RECT_F,
    sound_mute: D2D_RECT_F,
    sound_track: D2D_RECT_F,
    sound_out_btn: D2D_RECT_F,
    orb_theme: D2D_RECT_F,
    orb_icons: D2D_RECT_F,
    orb_spotlight: D2D_RECT_F,
    orb_glass: D2D_RECT_F,
    edit_pill: D2D_RECT_F,
}

fn compute_tahoe_zones(wf: f32, dpi: f32) -> TahoeCcZones {
    let pad = s(14.0, dpi);
    let gap = s(10.0, dpi);
    let inner_w = wf - pad * 2.0;
    let col_w = (inner_w - gap) * 0.5;
    let pill_h = s(54.0, dpi);
    let orb_d = s(54.0, dpi);

    let y1 = pad;
    let wifi_pill = D2D_RECT_F { left: pad, top: y1, right: pad + col_w, bottom: y1 + pill_h };
    let wifi_orb = D2D_RECT_F {
        left: wifi_pill.left + s(6.0, dpi),
        top: wifi_pill.top + s(6.0, dpi),
        right: wifi_pill.left + s(48.0, dpi),
        bottom: wifi_pill.bottom - s(6.0, dpi),
    };
    let y2 = wifi_pill.bottom + gap;
    let pair_gap = (col_w - orb_d * 2.0).max(s(8.0, dpi));
    let btn_bt = D2D_RECT_F { left: pad, top: y2, right: pad + orb_d, bottom: y2 + orb_d };
    let btn_airdrop = D2D_RECT_F { left: pad + orb_d + pair_gap, top: y2, right: pad + orb_d * 2.0 + pair_gap, bottom: y2 + orb_d };

    let r_left = pad + col_w + gap;
    let media_card = D2D_RECT_F { left: r_left, top: y1, right: pad + inner_w, bottom: y2 + orb_d };
    let ctrl_top = media_card.bottom - s(36.0, dpi);
    let btn_w = (col_w - s(20.0, dpi)) / 3.0;
    let media_prev = D2D_RECT_F { left: media_card.left + s(8.0, dpi), top: ctrl_top, right: media_card.left + s(8.0, dpi) + btn_w, bottom: media_card.bottom - s(8.0, dpi) };
    let media_play = D2D_RECT_F { left: media_prev.right + s(2.0, dpi), top: ctrl_top, right: media_prev.right + s(2.0, dpi) + btn_w, bottom: media_card.bottom - s(8.0, dpi) };
    let media_next = D2D_RECT_F { left: media_play.right + s(2.0, dpi), top: ctrl_top, right: media_card.right - s(8.0, dpi), bottom: media_card.bottom - s(8.0, dpi) };

    let y3 = media_card.bottom + gap;
    let focus_pill = D2D_RECT_F { left: pad, top: y3, right: pad + col_w, bottom: y3 + pill_h };
    let btn_stage = D2D_RECT_F { left: r_left, top: y3, right: r_left + orb_d, bottom: y3 + orb_d };
    let btn_menubar_style = D2D_RECT_F { left: pad + inner_w - orb_d, top: y3, right: pad + inner_w, bottom: y3 + orb_d };

    let y4 = y3 + pill_h + gap;
    let slider_card_h = s(60.0, dpi);
    let display_card = D2D_RECT_F { left: pad, top: y4, right: pad + inner_w, bottom: y4 + slider_card_h };
    let display_track = D2D_RECT_F {
        left: display_card.left + s(38.0, dpi),
        top: display_card.top + s(30.0, dpi),
        right: display_card.right - s(16.0, dpi),
        bottom: display_card.top + s(52.0, dpi),
    };

    let y5 = display_card.bottom + gap;
    let sound_card = D2D_RECT_F { left: pad, top: y5, right: pad + inner_w, bottom: y5 + slider_card_h };
    let out_d = s(24.0, dpi);
    let sound_out_btn = D2D_RECT_F {
        left: sound_card.right - s(12.0, dpi) - out_d,
        top: sound_card.top + s(29.0, dpi),
        right: sound_card.right - s(12.0, dpi),
        bottom: sound_card.top + s(29.0, dpi) + out_d,
    };
    let sound_mute = D2D_RECT_F {
        left: sound_card.left + s(12.0, dpi),
        top: sound_card.top + s(29.0, dpi),
        right: sound_card.left + s(36.0, dpi),
        bottom: sound_card.top + s(53.0, dpi),
    };
    let sound_track = D2D_RECT_F {
        left: sound_mute.right + s(4.0, dpi),
        top: sound_card.top + s(30.0, dpi),
        right: sound_out_btn.left - s(10.0, dpi),
        bottom: sound_card.top + s(52.0, dpi),
    };

    let y6 = sound_card.bottom + gap;
    let orb4_d = s(52.0, dpi);
    let orb4_gap = (inner_w - orb4_d * 4.0) / 3.0;
    let orb_theme = D2D_RECT_F { left: pad, top: y6, right: pad + orb4_d, bottom: y6 + orb4_d };
    let orb_icons = D2D_RECT_F { left: pad + (orb4_d + orb4_gap), top: y6, right: pad + (orb4_d + orb4_gap) + orb4_d, bottom: y6 + orb4_d };
    let orb_spotlight = D2D_RECT_F { left: pad + (orb4_d + orb4_gap) * 2.0, top: y6, right: pad + (orb4_d + orb4_gap) * 2.0 + orb4_d, bottom: y6 + orb4_d };
    let orb_glass = D2D_RECT_F { left: pad + inner_w - orb4_d, top: y6, right: pad + inner_w, bottom: y6 + orb4_d };

    let y7 = y6 + orb4_d + s(11.0, dpi);
    let edit_w = s(118.0, dpi);
    let edit_h = s(28.0, dpi);
    let edit_pill = D2D_RECT_F { left: (wf - edit_w) * 0.5, top: y7, right: (wf + edit_w) * 0.5, bottom: y7 + edit_h };

    TahoeCcZones {
        wifi_pill,
        wifi_orb,
        btn_bt,
        btn_airdrop,
        media_card,
        media_prev,
        media_play,
        media_next,
        focus_pill,
        btn_stage,
        btn_menubar_style,
        display_card,
        display_track,
        sound_card,
        sound_mute,
        sound_track,
        sound_out_btn,
        orb_theme,
        orb_icons,
        orb_spotlight,
        orb_glass,
        edit_pill,
    }
}

fn hit_rect(r: &D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn draw_cc_switch(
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
            &D2D1_ROUNDED_RECT { rect: rc, radiusX: h * 0.5, radiusY: h * 0.5 },
            if on { accent } else { off_b },
        );
        let kx = if on { rc.right - h * 0.5 } else { rc.left + h * 0.5 };
        canvas.rt.FillEllipse(
            &D2D1_ELLIPSE { point: D2D_POINT_2F { x: kx, y: (rc.top + rc.bottom) * 0.5 }, radiusX: h * 0.41, radiusY: h * 0.41 },
            white_b,
        );
    }
}

// ============================================================================
// IN-PLACE SUB-PAGES RENDERER (Wi-Fi, Bluetooth, Sound Output — ZERO Settings!)
// ============================================================================
fn paint_subpage(hwnd: HWND, st: &mut ControlCenterState, anim_p: f32) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi_scale;
    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let alpha_u8 = (ease * 255.0).round().clamp(18.0, 255.0) as u8;

    let row_count = match st.sub_page {
        SubPage::Wifi => st.wifi_networks.len(),
        SubPage::Bluetooth => st.bt_devices.len(),
        SubPage::SoundOutput => st.audio_devices.len(),
        SubPage::Main => 0,
    };
    let z = compute_subpage_zones(wf, hf, dpi, row_count, st.sub_page == SubPage::SoundOutput);

    let Some(canvas) = st.canvas.as_mut() else { return };
    if !canvas.begin_draw(w, h) { return; }

    let bmp_opt = st
        .backdrop
        .as_ref()
        .and_then(|(bw, bh, px)| canvas.create_bitmap_from_bgra(*bw, *bh, px));
    let full_rc = D2D_RECT_F { left: 0.0, top: 0.0, right: wf, bottom: hf };
    let is_dark = st.config.effective_is_dark();
    let (ar, ag, ab) = st.config.accent_rgb_f(false);

    canvas.draw_tahoe_liquid_glass(
        z.outer,
        s(22.0, dpi),
        &st.config,
        bmp_opt.as_ref().map(|b| (b, full_rc)),
        if is_dark { 2.15 } else { 2.50 },
        true,
        dpi,
    );

    let (tr, tg, tb) = if is_dark { (0.95, 0.96, 0.98) } else { (0.09, 0.10, 0.13) };
    let (mr, mg, mb) = if is_dark { (0.72, 0.76, 0.82) } else { (0.36, 0.39, 0.45) };

    let draw_row_bg = |rc: D2D_RECT_F, hovered: bool| {
        let rad = s(12.0, dpi);
        let (cr, cg, cb, ca) = if hovered {
            (ar, ag, ab, 0.94)
        } else if is_dark {
            (0.24, 0.27, 0.34, 0.56)
        } else {
            (1.0, 1.0, 1.0, 0.62)
        };
        if let Ok(bg) = canvas.solid_brush(cr, cg, cb, ca) {
            unsafe {
                canvas.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: rc, radiusX: rad, radiusY: rad },
                    &bg,
                );
            }
        }
    };

    if let (
        Ok(text_b),
        Ok(muted_b),
        Ok(white_b),
        Ok(white_dim),
        Ok(accent_b),
        Ok(danger_b),
        Ok(soft_b),
        Ok(sep_b),
        Ok(title_fmt),
        Ok(sub_fmt),
        Ok(center_fmt),
        Ok(right_fmt),
    ) = (
        canvas.solid_brush(tr, tg, tb, 0.96),
        canvas.solid_brush(mr, mg, mb, 0.88),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.98),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.80),
        canvas.solid_brush(ar, ag, ab, 0.96),
        canvas.solid_brush(0.88, 0.19, 0.22, 0.96),
        canvas.solid_brush(tr, tg, tb, if is_dark { 0.18 } else { 0.10 }),
        canvas.solid_brush(tr, tg, tb, if is_dark { 0.15 } else { 0.10 }),
        canvas.text_format(w!("Segoe UI Variable Display"), s(12.6, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(11.0, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(11.4, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(10.6, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
    ) {
        if st.hover_zone == 29 {
            unsafe {
                canvas.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: z.back_btn, radiusX: s(8.0, dpi), radiusY: s(8.0, dpi) },
                    &soft_b,
                );
            }
        }
        canvas.draw_text("‹ Control Center", &sub_fmt, z.back_btn, &accent_b);

        let hdr_y = z.back_btn.bottom + s(8.0, dpi);
        let il = z.outer.left + s(14.0, dpi);
        let ir = z.outer.right - s(14.0, dpi);

        match st.sub_page {
            SubPage::Wifi => {
                canvas.draw_text("Wi-Fi", &title_fmt, D2D_RECT_F { left: il, top: hdr_y, right: ir - s(52.0, dpi), bottom: hdr_y + s(26.0, dpi) }, &text_b);
                draw_cc_switch(canvas, z.toggle_sw, st.snapshot.wifi_radio_on, &accent_b, &sep_b, &white_b);
                let d1 = hdr_y + s(32.0, dpi);
                unsafe { canvas.rt.DrawLine(D2D_POINT_2F { x: il, y: d1 }, D2D_POINT_2F { x: ir, y: d1 }, &sep_b, 1.0, None); }

                if !st.snapshot.wifi_radio_on {
                    let msg = st.status_banner.as_deref().unwrap_or("Wi-Fi is Off — flip toggle above");
                    canvas.draw_text(msg, &sub_fmt, D2D_RECT_F { left: il, top: d1 + s(12.0, dpi), right: ir, bottom: d1 + s(38.0, dpi) }, &muted_b);
                } else {
                    let lbl = st.status_banner.as_deref().unwrap_or("Available & Saved Networks");
                    canvas.draw_text(lbl, &sub_fmt, D2D_RECT_F { left: il, top: d1 + s(5.0, dpi), right: ir, bottom: d1 + s(24.0, dpi) }, &muted_b);
                    if st.wifi_networks.is_empty() {
                        let fb = if st.snapshot.wifi_connected {
                            format!("{} · Active Network", st.snapshot.wifi_ssid)
                        } else {
                            "No Wi-Fi networks detected".into()
                        };
                        canvas.draw_text(&fb, &sub_fmt, D2D_RECT_F { left: il, top: d1 + s(30.0, dpi), right: ir, bottom: d1 + s(58.0, dpi) }, &text_b);
                    } else {
                        for (i, (net, rc)) in st.wifi_networks.iter().zip(z.rows.iter()).enumerate() {
                            let hovered = st.hover_zone == (30 + i as i32);
                            draw_row_bg(*rc, hovered);
                            let cx = rc.left + s(22.0, dpi);
                            let cy = (rc.top + rc.bottom) * 0.5;
                            unsafe {
                                canvas.rt.FillEllipse(
                                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: s(13.0, dpi), radiusY: s(13.0, dpi) },
                                    if hovered { &white_b } else if net.connected { &accent_b } else { &soft_b },
                                );
                            }
                            draw_wifi_signal(
                                canvas,
                                cx,
                                cy,
                                s(13.5, dpi),
                                net.signal_quality,
                                true,
                                if hovered { &accent_b } else if net.connected { &white_b } else { &text_b },
                                &sep_b,
                                1.45 * dpi,
                            );
                            let disp = truncate_cc(&net.ssid, 20);
                            canvas.draw_text(
                                &disp,
                                if net.connected { &title_fmt } else { &sub_fmt },
                                D2D_RECT_F { left: rc.left + s(42.0, dpi), top: rc.top, right: rc.right - s(88.0, dpi), bottom: rc.bottom },
                                if hovered { &white_b } else { &text_b },
                            );
                            if net.secured {
                                draw_padlock_icon(canvas, rc.right - s(78.0, dpi), cy, s(9.5, dpi), if hovered { &white_dim } else { &muted_b }, 1.1 * dpi);
                            }
                            let right_txt = if net.connected {
                                if hovered { "Disconnect" } else { "Connected" }
                            } else if hovered {
                                "Connect"
                            } else {
                                ""
                            };
                            if !right_txt.is_empty() {
                                canvas.draw_text(right_txt, &right_fmt, D2D_RECT_F { left: rc.right - s(76.0, dpi), top: rc.top, right: rc.right - s(10.0, dpi), bottom: rc.bottom }, if hovered { &white_dim } else { &muted_b });
                            }
                        }
                    }
                }
                draw_row_bg(z.footer_btn, st.hover_zone == 38);
                canvas.draw_text("Scan for Networks", &center_fmt, z.footer_btn, if st.hover_zone == 38 { &white_b } else { &accent_b });
            }

            SubPage::Bluetooth => {
                canvas.draw_text("Bluetooth", &title_fmt, D2D_RECT_F { left: il, top: hdr_y, right: ir - s(52.0, dpi), bottom: hdr_y + s(26.0, dpi) }, &text_b);
                draw_cc_switch(canvas, z.toggle_sw, st.snapshot.bt_radio_on, &accent_b, &sep_b, &white_b);
                let d1 = hdr_y + s(32.0, dpi);
                unsafe { canvas.rt.DrawLine(D2D_POINT_2F { x: il, y: d1 }, D2D_POINT_2F { x: ir, y: d1 }, &sep_b, 1.0, None); }

                if !st.snapshot.bt_radio_on {
                    let msg = st.status_banner.as_deref().unwrap_or("Bluetooth is Off — flip toggle above");
                    canvas.draw_text(msg, &sub_fmt, D2D_RECT_F { left: il, top: d1 + s(12.0, dpi), right: ir, bottom: d1 + s(38.0, dpi) }, &muted_b);
                } else {
                    let lbl = st.status_banner.as_deref().unwrap_or("Paired Devices");
                    canvas.draw_text(lbl, &sub_fmt, D2D_RECT_F { left: il, top: d1 + s(5.0, dpi), right: ir, bottom: d1 + s(24.0, dpi) }, &muted_b);
                    if st.bt_devices.is_empty() {
                        canvas.draw_text("No paired Bluetooth devices found", &sub_fmt, D2D_RECT_F { left: il, top: d1 + s(30.0, dpi), right: ir, bottom: d1 + s(58.0, dpi) }, &muted_b);
                    } else {
                        for (i, (dev, rc)) in st.bt_devices.iter().zip(z.rows.iter()).enumerate() {
                            let hovered = st.hover_zone == (30 + i as i32);
                            draw_row_bg(*rc, hovered);
                            let cx = rc.left + s(22.0, dpi);
                            let cy = (rc.top + rc.bottom) * 0.5;
                            unsafe {
                                canvas.rt.FillEllipse(
                                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: s(13.0, dpi), radiusY: s(13.0, dpi) },
                                    if hovered { &white_b } else if dev.connected { &accent_b } else { &soft_b },
                                );
                            }
                            let ic = if hovered { &accent_b } else if dev.connected { &white_b } else { &text_b };
                            match dev.kind {
                                BluetoothDeviceKind::Audio => draw_headphones_icon(canvas, cx, cy, s(13.5, dpi), ic, 1.45 * dpi),
                                _ => draw_bluetooth_rune(canvas, cx, cy, s(13.5, dpi), ic, 1.45 * dpi),
                            }
                            let disp = truncate_cc(&dev.name, 19);
                            canvas.draw_text(
                                &disp,
                                if dev.connected { &title_fmt } else { &sub_fmt },
                                D2D_RECT_F { left: rc.left + s(42.0, dpi), top: rc.top, right: rc.right - s(86.0, dpi), bottom: rc.bottom },
                                if hovered { &white_b } else { &text_b },
                            );
                            let st_lbl = if dev.connected {
                                if hovered { "Disconnect" } else { "Connected" }
                            } else if hovered {
                                "Connect"
                            } else {
                                "Not Connected"
                            };
                            canvas.draw_text(st_lbl, &right_fmt, D2D_RECT_F { left: rc.right - s(92.0, dpi), top: rc.top, right: rc.right - s(10.0, dpi), bottom: rc.bottom }, if hovered { &white_dim } else { &muted_b });
                        }
                    }
                }
                draw_row_bg(z.footer_btn, st.hover_zone == 38);
                canvas.draw_text("Refresh Devices", &center_fmt, z.footer_btn, if st.hover_zone == 38 { &white_b } else { &accent_b });
            }

            SubPage::SoundOutput => {
                let vol_lbl = if st.snapshot.volume_muted {
                    "Muted".into()
                } else {
                    format!("{}%", st.snapshot.volume_pct)
                };
                canvas.draw_text("Sound Output", &title_fmt, D2D_RECT_F { left: il, top: hdr_y, right: ir - s(60.0, dpi), bottom: hdr_y + s(24.0, dpi) }, &text_b);
                canvas.draw_text(&vol_lbl, &right_fmt, D2D_RECT_F { left: ir - s(66.0, dpi), top: hdr_y, right: ir, bottom: hdr_y + s(24.0, dpi) }, if st.snapshot.volume_muted { &danger_b } else { &muted_b });

                let mcx = (z.sound_mute.left + z.sound_mute.right) * 0.5;
                let mcy = (z.sound_mute.top + z.sound_mute.bottom) * 0.5;
                if st.hover_zone == 39 {
                    unsafe { canvas.rt.FillEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: mcx, y: mcy }, radiusX: s(12.0, dpi), radiusY: s(12.0, dpi) }, &soft_b); }
                }
                draw_speaker_icon(canvas, mcx, mcy, s(14.0, dpi), if st.snapshot.volume_muted { 0 } else { 15 }, if st.snapshot.volume_muted { &danger_b } else { &text_b }, 1.3 * dpi);
                if st.snapshot.volume_muted {
                    draw_mute_slash(canvas, mcx, mcy, s(12.5, dpi), &danger_b, 1.45 * dpi);
                }
                let frac = if st.snapshot.volume_muted { 0.0 } else { st.snapshot.volume_pct.min(100) as f32 / 100.0 };
                draw_tahoe_pill_slider(canvas, z.sound_track, frac, is_dark, dpi, st.snapshot.volume_muted);
                draw_speaker_icon(canvas, ir - s(10.0, dpi), mcy, s(14.0, dpi), 100, &muted_b, 1.25 * dpi);

                let d1 = hdr_y + s(62.0, dpi);
                unsafe { canvas.rt.DrawLine(D2D_POINT_2F { x: il, y: d1 }, D2D_POINT_2F { x: ir, y: d1 }, &sep_b, 1.0, None); }
                canvas.draw_text("Output Devices", &sub_fmt, D2D_RECT_F { left: il, top: d1 + s(5.0, dpi), right: ir, bottom: d1 + s(24.0, dpi) }, &muted_b);

                for (i, (dev, rc)) in st.audio_devices.iter().zip(z.rows.iter()).enumerate() {
                    let hovered = st.hover_zone == (30 + i as i32);
                    draw_row_bg(*rc, hovered);
                    let cx = rc.left + s(22.0, dpi);
                    let cy = (rc.top + rc.bottom) * 0.5;
                    unsafe {
                        canvas.rt.FillEllipse(
                            &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: s(13.0, dpi), radiusY: s(13.0, dpi) },
                            if hovered { &white_b } else if dev.is_default { &accent_b } else { &soft_b },
                        );
                    }
                    let ic = if hovered { &accent_b } else if dev.is_default { &white_b } else { &text_b };
                    match dev.kind {
                        AudioDeviceKind::Headphones => draw_headphones_icon(canvas, cx, cy, s(13.0, dpi), ic, 1.35 * dpi),
                        AudioDeviceKind::Bluetooth => draw_bluetooth_rune(canvas, cx, cy, s(13.0, dpi), ic, 1.35 * dpi),
                        _ => draw_speaker_icon(canvas, cx, cy, s(13.0, dpi), 80, ic, 1.25 * dpi),
                    }
                    let disp = truncate_cc(&dev.name, 26);
                    canvas.draw_text(
                        &disp,
                        if dev.is_default { &title_fmt } else { &sub_fmt },
                        D2D_RECT_F { left: rc.left + s(42.0, dpi), top: rc.top, right: rc.right - s(28.0, dpi), bottom: rc.bottom },
                        if hovered { &white_b } else { &text_b },
                    );
                    if dev.is_default {
                        let kx = rc.right - s(16.0, dpi);
                        let chk = if hovered { &white_b } else { &accent_b };
                        unsafe {
                            canvas.rt.DrawLine(D2D_POINT_2F { x: kx - s(3.2, dpi), y: cy }, D2D_POINT_2F { x: kx - s(0.8, dpi), y: cy + s(2.6, dpi) }, chk, 1.7 * dpi, None);
                            canvas.rt.DrawLine(D2D_POINT_2F { x: kx - s(0.8, dpi), y: cy + s(2.6, dpi) }, D2D_POINT_2F { x: kx + s(3.8, dpi), y: cy - s(2.8, dpi) }, chk, 1.7 * dpi, None);
                        }
                    }
                }
                draw_row_bg(z.footer_btn, st.hover_zone == 38);
                canvas.draw_text("Refresh Audio Outputs", &center_fmt, z.footer_btn, if st.hover_zone == 38 { &white_b } else { &accent_b });
            }

            SubPage::Main => {}
        }
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y, alpha_u8);
}

fn paint_control_center(hwnd: HWND, st: &mut ControlCenterState, anim_p: f32) {
    if st.sub_page != SubPage::Main {
        paint_subpage(hwnd, st, anim_p);
        return;
    }
    if st.config.control_center_style == CC_STYLE_TAHOE_MODULAR {
        paint_tahoe_modular(hwnd, st, anim_p);
        return;
    }

    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi_scale;
    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let slide_y = ((1.0 - ease) * -s(8.0, dpi)).round() as i32;
    let alpha_u8 = (ease * 255.0).round().clamp(18.0, 255.0) as u8;

    let Some(canvas) = st.canvas.as_mut() else { return };
    if !canvas.begin_draw(w, h) { return; }

    let bmp_opt = st
        .backdrop
        .as_ref()
        .and_then(|(bw, bh, px)| canvas.create_bitmap_from_bgra(*bw, *bh, px));
    let full_rc = D2D_RECT_F { left: 0.0, top: 0.0, right: wf, bottom: hf };
    let z = compute_mac_zones(wf, hf, dpi);
    let is_dark = st.config.effective_is_dark();
    let (ar, ag, ab) = st.config.accent_rgb_f(false);

    canvas.draw_tahoe_liquid_glass(
        z.outer,
        s(22.0, dpi),
        &st.config,
        bmp_opt.as_ref().map(|b| (b, full_rc)),
        if is_dark { 2.05 } else { 2.35 },
        true,
        dpi,
    );

    let (tr, tg, tb) = if is_dark { (0.95, 0.96, 0.98) } else { (0.09, 0.10, 0.13) };
    let (mr, mg, mb) = if is_dark { (0.72, 0.76, 0.82) } else { (0.36, 0.39, 0.45) };

    let draw_subcard = |rc: D2D_RECT_F, hovered: bool, active_fill: Option<(f32, f32, f32)>| {
        let rad = s(15.0, dpi);
        let (cr, cg, cb, ca) = if let Some((r, g, b)) = active_fill {
            (r, g, b, 0.92)
        } else if is_dark {
            (0.24, 0.27, 0.33, if hovered { 0.68 } else { 0.56 })
        } else {
            (1.0, 1.0, 1.0, if hovered { 0.78 } else { 0.62 })
        };
        if let Ok(bg) = canvas.solid_brush(cr, cg, cb, ca) {
            unsafe {
                canvas.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rc, radiusX: rad, radiusY: rad }, &bg);
            }
        }
        let rim_a = if is_dark { 0.16 } else { 0.68 };
        if let Ok(rim) = canvas.solid_brush(1.0, 1.0, 1.0, rim_a) {
            unsafe {
                canvas.rt.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F { left: rc.left + 0.5, top: rc.top + 0.5, right: rc.right - 0.5, bottom: rc.bottom - 0.5 },
                        radiusX: rad - 0.5,
                        radiusY: rad - 0.5,
                    },
                    &rim,
                    0.95,
                    None,
                );
            }
        }
    };

    if let (
        Ok(text_b),
        Ok(muted_b),
        Ok(white_b),
        Ok(accent_b),
        Ok(danger_b),
        Ok(purple_b),
        Ok(soft_circle),
        Ok(title_fmt),
        Ok(sub_fmt),
        Ok(center_fmt),
        Ok(right_fmt),
    ) = (
        canvas.solid_brush(tr, tg, tb, 0.96),
        canvas.solid_brush(mr, mg, mb, 0.88),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.98),
        canvas.solid_brush(ar, ag, ab, 0.96),
        canvas.solid_brush(0.88, 0.19, 0.22, 0.96),
        canvas.solid_brush(0.35, 0.34, 0.84, 0.96),
        canvas.solid_brush(tr, tg, tb, if is_dark { 0.18 } else { 0.10 }),
        canvas.text_format(w!("Segoe UI Variable Display"), s(12.2, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(10.5, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(10.5, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(10.5, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
    ) {
        // 1. Connectivity Card: Wi-Fi, Bluetooth, AirDrop/Glass
        draw_subcard(z.conn_card, false, None);
        let draw_conn_row = |rc: D2D_RECT_F, hovered: bool, active: bool, title: &str, sub: &str, kind: u8| {
            if hovered {
                unsafe {
                    canvas.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: rc, radiusX: s(10.0, dpi), radiusY: s(10.0, dpi) },
                        &soft_circle,
                    );
                }
            }
            let cx = rc.left + s(19.0, dpi);
            let cy = (rc.top + rc.bottom) * 0.5;
            let rad = s(14.0, dpi);
            unsafe {
                canvas.rt.FillEllipse(
                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: rad, radiusY: rad },
                    if active { &accent_b } else { &soft_circle },
                );
            }
            let gcol = if active { &white_b } else { &text_b };
            match kind {
                0 => draw_wifi_signal(canvas, cx, cy, s(14.5, dpi), 100, active, gcol, &muted_b, 1.5 * dpi),
                1 => draw_bluetooth_rune(canvas, cx, cy, s(14.5, dpi), gcol, 1.5 * dpi),
                _ => draw_airdrop_waves(canvas, cx, cy, s(15.5, dpi), gcol, 1.45 * dpi),
            }
            canvas.draw_text(
                title,
                &title_fmt,
                D2D_RECT_F { left: rc.left + s(39.0, dpi), top: rc.top + s(4.0, dpi), right: rc.right - s(12.0, dpi), bottom: cy + s(1.0, dpi) },
                &text_b,
            );
            canvas.draw_text(
                sub,
                &sub_fmt,
                D2D_RECT_F { left: rc.left + s(39.0, dpi), top: cy - s(1.0, dpi), right: rc.right - s(4.0, dpi), bottom: rc.bottom - s(3.0, dpi) },
                &muted_b,
            );
        };

        let wifi_sub = if st.snapshot.wifi_radio_on {
            format!("{} ›", truncate_cc(&st.snapshot.wifi_ssid, 12))
        } else {
            "Off ›".to_string()
        };
        let bt_sub = if st.snapshot.bt_radio_on {
            if st.snapshot.bt_connected_count > 0 {
                format!("{} On ›", st.snapshot.bt_connected_count)
            } else {
                "On ›".to_string()
            }
        } else {
            "Off ›".to_string()
        };
        draw_conn_row(z.row_wifi, st.hover_zone == 0, st.snapshot.wifi_radio_on, "Wi-Fi", &wifi_sub, 0);
        draw_conn_row(z.row_bt, st.hover_zone == 1, st.snapshot.bt_radio_on, "Bluetooth", &bt_sub, 1);
        draw_conn_row(
            z.row_airdrop,
            st.hover_zone == 2,
            st.config.enable_windows != 0,
            "Liquid Glass",
            if st.config.enable_windows != 0 { st.config.palette().label } else { "Off" },
            2,
        );

        // 2. Focus Card
        let focus_on = st.config.focus_mode != 0;
        draw_subcard(z.focus_card, st.hover_zone == 4, None);
        let fcx = z.focus_card.left + s(24.0, dpi);
        let fcy = (z.focus_card.top + z.focus_card.bottom) * 0.5;
        unsafe {
            canvas.rt.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: fcx, y: fcy }, radiusX: s(14.5, dpi), radiusY: s(14.5, dpi) },
                if focus_on { &purple_b } else { &soft_circle },
            );
        }
        draw_moon_icon(canvas, fcx, fcy, s(14.0, dpi), if focus_on { &white_b } else { &text_b });
        canvas.draw_text("Focus", &title_fmt, D2D_RECT_F { left: z.focus_card.left + s(46.0, dpi), top: z.focus_card.top + s(10.0, dpi), right: z.focus_card.right - s(8.0, dpi), bottom: fcy + s(2.0, dpi) }, &text_b);
        canvas.draw_text(if focus_on { "Do Not Disturb" } else { "Off" }, &sub_fmt, D2D_RECT_F { left: z.focus_card.left + s(46.0, dpi), top: fcy, right: z.focus_card.right - s(8.0, dpi), bottom: z.focus_card.bottom - s(10.0, dpi) }, &muted_b);

        // 3. Stage Manager & Tahoe Style Tiles
        let sm_on = st.config.stage_manager_enabled != 0;
        draw_subcard(z.stage_card, st.hover_zone == 5, if sm_on { Some((ar, ag, ab)) } else { None });
        draw_stage_manager_icon(canvas, (z.stage_card.left + z.stage_card.right) * 0.5, z.stage_card.top + s(26.0, dpi), s(24.0, dpi), if sm_on { &white_b } else { &text_b });
        canvas.draw_text("Stage\nManager", &center_fmt, D2D_RECT_F { left: z.stage_card.left + s(4.0, dpi), top: z.stage_card.top + s(43.0, dpi), right: z.stage_card.right - s(4.0, dpi), bottom: z.stage_card.bottom - s(4.0, dpi) }, if sm_on { &white_b } else { &text_b });

        let clear_bar = st.config.menubar_transparent != 0;
        draw_subcard(z.mirror_card, st.hover_zone == 6, if clear_bar { Some((ar, ag, ab)) } else { None });
        draw_screen_mirror_icon(canvas, (z.mirror_card.left + z.mirror_card.right) * 0.5, z.mirror_card.top + s(26.0, dpi), s(24.0, dpi), if clear_bar { &white_b } else { &text_b }, 1.55 * dpi);
        canvas.draw_text("Clear\nMenu Bar", &center_fmt, D2D_RECT_F { left: z.mirror_card.left + s(4.0, dpi), top: z.mirror_card.top + s(43.0, dpi), right: z.mirror_card.right - s(4.0, dpi), bottom: z.mirror_card.bottom - s(4.0, dpi) }, if clear_bar { &white_b } else { &text_b });

        // 4. Display Brightness Card (Tahoe 26 Pill Slider)
        draw_subcard(z.display_card, st.hover_zone == 7 || st.dragging == DragSlider::Display, None);
        let disp_pct = st.snapshot.brightness_pct.clamp(10, 100);
        let disp_lbl = format!("{}%", disp_pct);
        canvas.draw_text("Display", &title_fmt, D2D_RECT_F { left: z.display_card.left + s(13.0, dpi), top: z.display_card.top + s(8.0, dpi), right: z.display_card.right - s(54.0, dpi), bottom: z.display_card.top + s(26.0, dpi) }, &text_b);
        canvas.draw_text(&disp_lbl, &right_fmt, D2D_RECT_F { left: z.display_card.right - s(60.0, dpi), top: z.display_card.top + s(8.0, dpi), right: z.display_card.right - s(13.0, dpi), bottom: z.display_card.top + s(26.0, dpi) }, &muted_b);
        draw_sun_icon(canvas, z.display_card.left + s(22.0, dpi), (z.display_track.top + z.display_track.bottom) * 0.5, s(14.0, dpi), &muted_b, 1.3 * dpi);
        draw_tahoe_pill_slider(canvas, z.display_track, ((disp_pct.saturating_sub(10)) as f32 / 90.0).clamp(0.0, 1.0), is_dark, dpi, false);

        // 5. Sound Card (Tahoe 26 Pill Slider + Mute Button + In-Place Output Picker Button)
        draw_subcard(z.sound_card, st.hover_zone == 8 || st.dragging == DragSlider::Sound, None);
        let vol_pct = st.snapshot.volume_pct.min(100);
        let vol_lbl = if st.snapshot.volume_muted { "Muted".to_string() } else { format!("{}%", vol_pct) };
        canvas.draw_text("Sound", &title_fmt, D2D_RECT_F { left: z.sound_card.left + s(13.0, dpi), top: z.sound_card.top + s(8.0, dpi), right: z.sound_card.right - s(54.0, dpi), bottom: z.sound_card.top + s(26.0, dpi) }, &text_b);
        canvas.draw_text(&vol_lbl, &right_fmt, D2D_RECT_F { left: z.sound_card.right - s(60.0, dpi), top: z.sound_card.top + s(8.0, dpi), right: z.sound_card.right - s(13.0, dpi), bottom: z.sound_card.top + s(26.0, dpi) }, if st.snapshot.volume_muted { &danger_b } else { &muted_b });

        let mcx = (z.sound_mute_btn.left + z.sound_mute_btn.right) * 0.5;
        let mcy = (z.sound_mute_btn.top + z.sound_mute_btn.bottom) * 0.5;
        draw_speaker_icon(canvas, mcx, mcy, s(14.0, dpi), if st.snapshot.volume_muted { 0 } else { vol_pct }, if st.snapshot.volume_muted { &danger_b } else { &text_b }, 1.3 * dpi);
        if st.snapshot.volume_muted {
            draw_mute_slash(canvas, mcx, mcy, s(12.5, dpi), &danger_b, 1.4 * dpi);
        }
        draw_tahoe_pill_slider(canvas, z.sound_track, if st.snapshot.volume_muted { 0.0 } else { vol_pct as f32 / 100.0 }, is_dark, dpi, st.snapshot.volume_muted);

        let ocx = (z.sound_out_btn.left + z.sound_out_btn.right) * 0.5;
        let ocy = (z.sound_out_btn.top + z.sound_out_btn.bottom) * 0.5;
        let orad = (z.sound_out_btn.right - z.sound_out_btn.left) * 0.5;
        unsafe {
            canvas.rt.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: ocx, y: ocy }, radiusX: orad, radiusY: orad },
                if st.hover_zone == 16 { &accent_b } else { &soft_circle },
            );
        }
        draw_airdrop_waves(canvas, ocx, ocy, s(12.5, dpi), if st.hover_zone == 16 { &white_b } else { &text_b }, 1.25 * dpi);

        // 6. Now Playing Card
        draw_subcard(z.media_card, st.hover_zone == 9, None);
        let art_sz = s(44.0, dpi);
        let art_rc = D2D_RECT_F {
            left: z.media_card.left + s(11.0, dpi),
            top: (z.media_card.top + z.media_card.bottom - art_sz) * 0.5,
            right: z.media_card.left + s(11.0, dpi) + art_sz,
            bottom: (z.media_card.top + z.media_card.bottom + art_sz) * 0.5,
        };
        let art_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 1.0, g: 0.34, b: 0.44, a: 0.96 } },
            D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.68, g: 0.24, b: 0.88, a: 0.96 } },
        ];
        if let Ok(ag_br) = canvas.linear_gradient(D2D_POINT_2F { x: art_rc.left, y: art_rc.top }, D2D_POINT_2F { x: art_rc.right, y: art_rc.bottom }, &art_stops) {
            unsafe { canvas.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: art_rc, radiusX: s(10.0, dpi), radiusY: s(10.0, dpi) }, &ag_br); }
        }
        canvas.draw_text("♫", &center_fmt, art_rc, &white_b);
        canvas.draw_text("Now Playing", &title_fmt, D2D_RECT_F { left: art_rc.right + s(10.0, dpi), top: z.media_card.top + s(14.0, dpi), right: z.media_prev.left - s(4.0, dpi), bottom: z.media_card.top + s(32.0, dpi) }, &text_b);
        let audio_sub = truncate_cc(&st.snapshot.active_audio_device, 18);
        canvas.draw_text(&audio_sub, &sub_fmt, D2D_RECT_F { left: art_rc.right + s(10.0, dpi), top: z.media_card.top + s(32.0, dpi), right: z.media_prev.left - s(4.0, dpi), bottom: z.media_card.bottom - s(12.0, dpi) }, &muted_b);

        for (rc, lbl, zid) in [
            (z.media_prev, "◀◀", 17),
            (z.media_play, if st.media_playing { "❚❚" } else { "▶" }, 14),
            (z.media_next, "▶▶", 15),
        ] {
            if st.hover_zone == zid {
                unsafe { canvas.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rc, radiusX: s(8.0, dpi), radiusY: s(8.0, dpi) }, &soft_circle); }
            }
            canvas.draw_text(lbl, &center_fmt, rc, &text_b);
        }
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y + slide_y, alpha_u8);
}

// ============================================================================
// TAHOE 26 MODULAR LIQUID GLASS CONTROL CENTER (Matches `frame_11m35s.png`!)
// ============================================================================
fn paint_tahoe_modular(hwnd: HWND, st: &mut ControlCenterState, anim_p: f32) {
    let w = st.win_w.max(1);
    let h = st.win_h.max(1);
    let wf = w as f32;
    let hf = h as f32;
    let dpi = st.dpi_scale;

    let ease = 1.0 - (1.0 - anim_p.clamp(0.0, 1.0)).powi(3);
    let slide_y = ((1.0 - ease) * -s(10.0, dpi)).round() as i32;
    let alpha_u8 = (ease * 255.0).round().clamp(16.0, 255.0) as u8;

    let Some(canvas) = st.canvas.as_mut() else { return };
    if !canvas.begin_draw(w, h) { return; }

    let bmp_opt = st
        .backdrop
        .as_ref()
        .and_then(|(bw, bh, px)| canvas.create_bitmap_from_bgra(*bw, *bh, px));
    let full_rc = D2D_RECT_F { left: 0.0, top: 0.0, right: wf, bottom: hf };
    let z = compute_tahoe_zones(wf, dpi);
    let is_dark = st.config.effective_is_dark();
    let (ar, ag, ab) = st.config.accent_rgb_f(false);
    let (ah_r, ah_g, ah_b) = st.config.accent_rgb_f(true);

    let draw_module = |rc: D2D_RECT_F, rad: f32, hovered: bool, active_white: bool, active_tint: bool| {
        if active_white {
            // Exact `frame_11m35s.png`: active Bluetooth/AirDrop orbs are crisp luminous white circles!
            canvas.draw_soft_shadow(rc, rad, dpi, 0.9);
            if let Ok(wb) = canvas.solid_brush(1.0, 1.0, 1.0, if hovered { 1.0 } else { 0.96 }) {
                unsafe {
                    canvas.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rc, radiusX: rad, radiusY: rad }, &wb);
                }
            }
            return;
        }
        let boost = if hovered { 1.28 } else { 1.02 };
        canvas.draw_tahoe_liquid_glass(
            rc,
            rad,
            &st.config,
            bmp_opt.as_ref().map(|b| (b, full_rc)),
            boost,
            true,
            dpi,
        );
        if active_tint {
            if let Ok(tint_b) = canvas.solid_brush(ar, ag, ab, if is_dark { 0.36 } else { 0.28 }) {
                unsafe {
                    canvas.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rc, radiusX: rad, radiusY: rad }, &tint_b);
                }
            }
        }
    };

    if let (
        Ok(white_b),
        Ok(white_sub),
        Ok(accent_b),
        Ok(danger_b),
        Ok(track_b),
        Ok(title_fmt),
        Ok(sub_fmt),
        Ok(center_fmt),
        Ok(glyph_fmt),
        Ok(right_fmt),
    ) = (
        canvas.solid_brush(1.0, 1.0, 1.0, 0.97),
        canvas.solid_brush(0.95, 0.98, 1.0, 0.80),
        canvas.solid_brush(ar, ag, ab, 0.96),
        canvas.solid_brush(1.0, 0.36, 0.34, 0.96),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.26),
        canvas.text_format(w!("Segoe UI Variable Display"), s(12.2, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(10.4, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(11.4, dpi), DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Display"), s(17.5, dpi), DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
        canvas.text_format(w!("Segoe UI Variable Text"), s(10.5, dpi), DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_PARAGRAPH_ALIGNMENT_CENTER),
    ) {
        // 1. Wi-Fi Liquid Glass Pill (`frame_11m35s.png`): white circle badge left + Wi-Fi / SSID right
        let pill_r = (z.wifi_pill.bottom - z.wifi_pill.top) * 0.5;
        draw_module(z.wifi_pill, pill_r, st.hover_zone == 0, false, false);
        let wcx = z.wifi_pill.left + s(27.0, dpi);
        let wcy = (z.wifi_pill.top + z.wifi_pill.bottom) * 0.5;
        unsafe {
            canvas.rt.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: wcx, y: wcy }, radiusX: s(17.5, dpi), radiusY: s(17.5, dpi) },
                if st.snapshot.wifi_radio_on { &white_b } else { &track_b },
            );
        }
        draw_wifi_signal(
            canvas,
            wcx,
            wcy,
            s(15.5, dpi),
            100,
            st.snapshot.wifi_radio_on,
            if st.snapshot.wifi_radio_on { &accent_b } else { &white_b },
            &track_b,
            1.6 * dpi,
        );
        canvas.draw_text_shadowed("Wi-Fi", &title_fmt, D2D_RECT_F { left: z.wifi_pill.left + s(51.0, dpi), top: z.wifi_pill.top + s(8.0, dpi), right: z.wifi_pill.right - s(10.0, dpi), bottom: z.wifi_pill.top + s(27.0, dpi) }, &white_b, 0.28, dpi);
        let wsub = if st.snapshot.wifi_radio_on { truncate_cc(&st.snapshot.wifi_ssid, 12) } else { "Off".into() };
        canvas.draw_text_shadowed(&wsub, &sub_fmt, D2D_RECT_F { left: z.wifi_pill.left + s(51.0, dpi), top: z.wifi_pill.top + s(27.0, dpi), right: z.wifi_pill.right - s(10.0, dpi), bottom: z.wifi_pill.bottom - s(7.0, dpi) }, &white_sub, 0.24, dpi);

        // 2. Bluetooth & AirDrop/Glass Orbs (`frame_11m35s.png`: active = pure white circle + blue icon!)
        let bt_on = st.snapshot.bt_radio_on;
        draw_module(z.btn_bt, (z.btn_bt.right - z.btn_bt.left) * 0.5, st.hover_zone == 1, bt_on, false);
        draw_bluetooth_rune(
            canvas,
            (z.btn_bt.left + z.btn_bt.right) * 0.5,
            (z.btn_bt.top + z.btn_bt.bottom) * 0.5,
            s(18.5, dpi),
            if bt_on { &accent_b } else { &white_b },
            1.75 * dpi,
        );

        let glass_on = st.config.enable_windows != 0;
        draw_module(z.btn_airdrop, (z.btn_airdrop.right - z.btn_airdrop.left) * 0.5, st.hover_zone == 2, glass_on, false);
        draw_airdrop_waves(
            canvas,
            (z.btn_airdrop.left + z.btn_airdrop.right) * 0.5,
            (z.btn_airdrop.top + z.btn_airdrop.bottom) * 0.5,
            s(18.5, dpi),
            if glass_on { &accent_b } else { &white_b },
            1.6 * dpi,
        );

        // 3. Now Playing Square Liquid Glass Card (`frame_11m35s.png`)
        draw_module(z.media_card, s(24.0, dpi), st.hover_zone == 3, false, false);
        let art_rc = D2D_RECT_F { left: z.media_card.left + s(14.0, dpi), top: z.media_card.top + s(13.0, dpi), right: z.media_card.left + s(50.0, dpi), bottom: z.media_card.top + s(49.0, dpi) };
        let art_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: ah_r, g: ah_g, b: ah_b, a: 0.88 } },
            D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: ar, g: ag, b: ab, a: 0.72 } },
        ];
        if let Ok(abg) = canvas.vertical_gradient(art_rc.top, art_rc.bottom, &art_stops) {
            unsafe { canvas.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: art_rc, radiusX: s(10.0, dpi), radiusY: s(10.0, dpi) }, &abg); }
        }
        canvas.draw_text("♫", &glyph_fmt, art_rc, &white_b);
        canvas.draw_text_shadowed("Now Playing", &title_fmt, D2D_RECT_F { left: z.media_card.left + s(14.0, dpi), top: z.media_card.top + s(53.0, dpi), right: z.media_card.right - s(10.0, dpi), bottom: z.media_card.top + s(71.0, dpi) }, &white_b, 0.30, dpi);
        let dev_short = truncate_cc(&st.snapshot.active_audio_device, 16);
        canvas.draw_text_shadowed(&dev_short, &sub_fmt, D2D_RECT_F { left: z.media_card.left + s(14.0, dpi), top: z.media_card.top + s(69.0, dpi), right: z.media_card.right - s(10.0, dpi), bottom: z.media_card.top + s(84.0, dpi) }, &white_sub, 0.25, dpi);
        for (rc, lbl, hz) in [
            (z.media_prev, "◀◀", 17),
            (z.media_play, if st.media_playing { "❚❚" } else { "▶" }, 14),
            (z.media_next, "▶▶", 15),
        ] {
            if st.hover_zone == hz {
                unsafe { canvas.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rc, radiusX: s(8.0, dpi), radiusY: s(8.0, dpi) }, &track_b); }
            }
            canvas.draw_text_shadowed(lbl, &center_fmt, rc, &white_b, 0.25, dpi);
        }

        // 4. Focus Pill + Stage Manager & Clear Menu Bar Orbs
        let fr = (z.focus_pill.bottom - z.focus_pill.top) * 0.5;
        draw_module(z.focus_pill, fr, st.hover_zone == 4, false, st.config.focus_mode != 0);
        let fcx = z.focus_pill.left + s(27.0, dpi);
        let fcy = (z.focus_pill.top + z.focus_pill.bottom) * 0.5;
        unsafe {
            canvas.rt.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: fcx, y: fcy }, radiusX: s(17.5, dpi), radiusY: s(17.5, dpi) },
                if st.config.focus_mode != 0 { &white_b } else { &track_b },
            );
        }
        draw_moon_icon(canvas, fcx, fcy, s(15.0, dpi), if st.config.focus_mode != 0 { &accent_b } else { &white_b });
        canvas.draw_text_shadowed("Focus", &title_fmt, D2D_RECT_F { left: z.focus_pill.left + s(51.0, dpi), top: z.focus_pill.top + s(8.0, dpi), right: z.focus_pill.right - s(10.0, dpi), bottom: z.focus_pill.top + s(27.0, dpi) }, &white_b, 0.28, dpi);
        canvas.draw_text_shadowed(if st.config.focus_mode != 0 { "On" } else { "Off" }, &sub_fmt, D2D_RECT_F { left: z.focus_pill.left + s(51.0, dpi), top: z.focus_pill.top + s(27.0, dpi), right: z.focus_pill.right - s(10.0, dpi), bottom: z.focus_pill.bottom - s(7.0, dpi) }, &white_sub, 0.24, dpi);

        draw_module(z.btn_stage, (z.btn_stage.right - z.btn_stage.left) * 0.5, st.hover_zone == 5, false, st.config.stage_manager_enabled != 0);
        draw_stage_manager_icon(canvas, (z.btn_stage.left + z.btn_stage.right) * 0.5, (z.btn_stage.top + z.btn_stage.bottom) * 0.5, s(20.0, dpi), &white_b);
        draw_module(z.btn_menubar_style, (z.btn_menubar_style.right - z.btn_menubar_style.left) * 0.5, st.hover_zone == 6, false, st.config.menubar_transparent != 0);
        draw_screen_mirror_icon(canvas, (z.btn_menubar_style.left + z.btn_menubar_style.right) * 0.5, (z.btn_menubar_style.top + z.btn_menubar_style.bottom) * 0.5, s(20.0, dpi), &white_b, 1.5 * dpi);

        // 5. Display Brightness Pill Slider Card (`frame_11m35s.png`)
        let disp_pct = st.snapshot.brightness_pct.clamp(10, 100);
        let disp_lbl = format!("{}%", disp_pct);
        draw_module(z.display_card, s(22.0, dpi), st.hover_zone == 7 || st.dragging == DragSlider::Display, false, false);
        canvas.draw_text_shadowed("Display", &title_fmt, D2D_RECT_F { left: z.display_card.left + s(15.0, dpi), top: z.display_card.top + s(7.0, dpi), right: z.display_card.right - s(64.0, dpi), bottom: z.display_card.top + s(25.0, dpi) }, &white_b, 0.28, dpi);
        canvas.draw_text_shadowed(&disp_lbl, &right_fmt, D2D_RECT_F { left: z.display_card.right - s(70.0, dpi), top: z.display_card.top + s(7.0, dpi), right: z.display_card.right - s(15.0, dpi), bottom: z.display_card.top + s(25.0, dpi) }, &white_sub, 0.24, dpi);
        draw_sun_icon(canvas, z.display_card.left + s(24.0, dpi), (z.display_track.top + z.display_track.bottom) * 0.5, s(14.0, dpi), &white_b, 1.3 * dpi);
        draw_tahoe_pill_slider(canvas, z.display_track, ((disp_pct.saturating_sub(10)) as f32 / 90.0).clamp(0.0, 1.0), true, dpi, false);

        // 6. Sound Pill Slider Card (`frame_11m35s.png`!) + Mute + Output Switcher
        let vol_pct = st.snapshot.volume_pct.min(100);
        let vol_lbl = if st.snapshot.volume_muted { "Muted".into() } else { format!("{}%", vol_pct) };
        draw_module(z.sound_card, s(22.0, dpi), st.hover_zone == 8 || st.dragging == DragSlider::Sound, false, false);
        canvas.draw_text_shadowed("Sound", &title_fmt, D2D_RECT_F { left: z.sound_card.left + s(15.0, dpi), top: z.sound_card.top + s(7.0, dpi), right: z.sound_card.right - s(64.0, dpi), bottom: z.sound_card.top + s(25.0, dpi) }, &white_b, 0.28, dpi);
        canvas.draw_text_shadowed(&vol_lbl, &right_fmt, D2D_RECT_F { left: z.sound_card.right - s(70.0, dpi), top: z.sound_card.top + s(7.0, dpi), right: z.sound_card.right - s(15.0, dpi), bottom: z.sound_card.top + s(25.0, dpi) }, if st.snapshot.volume_muted { &danger_b } else { &white_sub }, 0.24, dpi);

        let mcx = (z.sound_mute.left + z.sound_mute.right) * 0.5;
        let mcy = (z.sound_mute.top + z.sound_mute.bottom) * 0.5;
        draw_speaker_icon(canvas, mcx, mcy, s(14.0, dpi), if st.snapshot.volume_muted { 0 } else { vol_pct }, if st.snapshot.volume_muted { &danger_b } else { &white_b }, 1.3 * dpi);
        if st.snapshot.volume_muted {
            draw_mute_slash(canvas, mcx, mcy, s(12.5, dpi), &danger_b, 1.45 * dpi);
        }
        draw_tahoe_pill_slider(canvas, z.sound_track, if st.snapshot.volume_muted { 0.0 } else { vol_pct as f32 / 100.0 }, true, dpi, st.snapshot.volume_muted);

        let ocx = (z.sound_out_btn.left + z.sound_out_btn.right) * 0.5;
        let ocy = (z.sound_out_btn.top + z.sound_out_btn.bottom) * 0.5;
        let orad = (z.sound_out_btn.right - z.sound_out_btn.left) * 0.5;
        unsafe {
            canvas.rt.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: ocx, y: ocy }, radiusX: orad, radiusY: orad },
                if st.hover_zone == 16 { &white_b } else { &track_b },
            );
        }
        draw_airdrop_waves(canvas, ocx, ocy, s(12.5, dpi), if st.hover_zone == 16 { &accent_b } else { &white_b }, 1.3 * dpi);

        // 7. Bottom Row 4 Circular Quick Orbs (`frame_11m35s.png`)
        let icon_sym = match st.config.icon_style {
            ICON_STYLE_DARK => "◐",
            ICON_STYLE_CLEAR => "◇",
            ICON_STYLE_TINTED => "◉",
            _ => "❖",
        };
        for (orc, sym, zid, tinted) in [
            (z.orb_theme, if is_dark { "☀" } else { "◑" }, 9, is_dark),
            (z.orb_icons, icon_sym, 10, st.config.icon_style != 0),
            (z.orb_spotlight, "⌕", 11, false),
            (z.orb_glass, "✦", 12, false),
        ] {
            draw_module(orc, (orc.right - orc.left) * 0.5, st.hover_zone == zid, false, tinted);
            canvas.draw_text_shadowed(sym, &glyph_fmt, orc, &white_b, 0.28, dpi);
        }

        // 8. Centered "Edit Controls" Floating Liquid Glass Pill (`frame_11m35s.png`)
        draw_module(z.edit_pill, (z.edit_pill.bottom - z.edit_pill.top) * 0.5, st.hover_zone == 13, false, false);
        canvas.draw_text_shadowed("Edit Controls", &center_fmt, z.edit_pill, &white_b, 0.26, dpi);
    }

    canvas.end_draw_layered(hwnd, st.screen_x, st.screen_y + slide_y, alpha_u8);
}

fn update_slider_from_x(st: &mut ControlCenterState, slider: DragSlider, x: f32) {
    let pad = s(12.0, st.dpi_scale);
    let track = if st.sub_page == SubPage::SoundOutput {
        compute_subpage_zones(st.win_w as f32, st.win_h as f32, st.dpi_scale, st.audio_devices.len(), true).sound_track
    } else if st.config.control_center_style == CC_STYLE_TAHOE_MODULAR {
        let z = compute_tahoe_zones(st.win_w as f32, st.dpi_scale);
        match slider {
            DragSlider::Display => z.display_track,
            DragSlider::Sound => z.sound_track,
            DragSlider::None => return,
        }
    } else {
        let z = compute_mac_zones(st.win_w as f32, st.win_h as f32, st.dpi_scale);
        match slider {
            DragSlider::Display => z.display_track,
            DragSlider::Sound => z.sound_track,
            DragSlider::None => return,
        }
    };

    let frac = ((x - (track.left + pad)) / (track.right - track.left - pad * 2.0).max(1.0)).clamp(0.0, 1.0);
    match slider {
        DragSlider::Display => {
            let pct = (10.0 + frac * 90.0).round() as u32;
            if pct != st.snapshot.brightness_pct {
                st.snapshot.brightness_pct = pct;
                st.config.display_brightness = pct.clamp(20, 100);
                let _ = set_display_brightness_pct(pct);
                dispatch_host_action(HOST_ACTION_SET_BRIGHTNESS, pct.clamp(20, 100));
            }
        }
        DragSlider::Sound => {
            let pct = (frac * 100.0).round() as u32;
            if pct != st.snapshot.volume_pct || st.snapshot.volume_muted {
                st.snapshot.volume_pct = pct;
                st.snapshot.volume_muted = pct == 0;
                let _ = set_master_volume_pct(pct);
                dispatch_host_action(HOST_ACTION_SET_VOLUME, pct);
            }
        }
        DragSlider::None => {}
    }
}

unsafe extern "system" fn cc_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut ControlCenterState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam.0 == TIMER_CC_ANIM {
                let p = (st.anim_start.elapsed().as_secs_f32() / 0.16).clamp(0.0, 1.0);
                paint_control_center(hwnd, st, p);
                if p >= 1.0 {
                    let _ = KillTimer(hwnd, TIMER_CC_ANIM);
                }
            } else if wparam.0 == TIMER_CC_REFRESH {
                let _ = KillTimer(hwnd, TIMER_CC_REFRESH);
                st.status_banner = None;
                refresh_subpage_data(st);
                paint_control_center(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            let low = (wparam.0 & 0xFFFF) as u32;
            if low == WA_INACTIVE && st.anim_start.elapsed().as_millis() > 260 {
                st.dragging = DragSlider::None;
                let _ = ReleaseCapture();
                let _ = KillTimer(hwnd, TIMER_CC_ANIM);
                let _ = KillTimer(hwnd, TIMER_CC_REFRESH);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 as u16 == VK_ESCAPE.0 {
                if st.sub_page != SubPage::Main {
                    st.sub_page = SubPage::Main;
                    st.status_banner = None;
                    st.hover_zone = -1;
                    paint_control_center(hwnd, st, 1.0);
                } else {
                    let _ = KillTimer(hwnd, TIMER_CC_ANIM);
                    let _ = KillTimer(hwnd, TIMER_CC_REFRESH);
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as i16;
            if st.sub_page == SubPage::SoundOutput || st.hover_zone == 8 {
                let next = (st.snapshot.volume_pct as i32 + if delta > 0 { 4 } else { -4 }).clamp(0, 100) as u32;
                st.snapshot.volume_pct = next;
                st.snapshot.volume_muted = next == 0;
                let _ = set_master_volume_pct(next);
                dispatch_host_action(HOST_ACTION_SET_VOLUME, next);
                paint_control_center(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            if st.dragging != DragSlider::None {
                let sdr = st.dragging;
                update_slider_from_x(st, sdr, x);
                paint_control_center(hwnd, st, 1.0);
                return LRESULT(0);
            }

            let hz = if st.sub_page != SubPage::Main {
                let cnt = match st.sub_page {
                    SubPage::Wifi => st.wifi_networks.len(),
                    SubPage::Bluetooth => st.bt_devices.len(),
                    SubPage::SoundOutput => st.audio_devices.len(),
                    SubPage::Main => 0,
                };
                let z = compute_subpage_zones(st.win_w as f32, st.win_h as f32, st.dpi_scale, cnt, st.sub_page == SubPage::SoundOutput);
                if hit_rect(&z.back_btn, x, y) { 29 }
                else if st.sub_page == SubPage::SoundOutput && hit_rect(&z.sound_mute, x, y) { 39 }
                else if let Some(ri) = z.rows.iter().position(|r| hit_rect(r, x, y)) { 30 + ri as i32 }
                else if hit_rect(&z.footer_btn, x, y) { 38 }
                else { -1 }
            } else if st.config.control_center_style == CC_STYLE_TAHOE_MODULAR {
                let z = compute_tahoe_zones(st.win_w as f32, st.dpi_scale);
                if hit_rect(&z.wifi_pill, x, y) { 0 }
                else if hit_rect(&z.btn_bt, x, y) { 1 }
                else if hit_rect(&z.btn_airdrop, x, y) { 2 }
                else if hit_rect(&z.media_prev, x, y) { 17 }
                else if hit_rect(&z.media_play, x, y) { 14 }
                else if hit_rect(&z.media_next, x, y) { 15 }
                else if hit_rect(&z.media_card, x, y) { 3 }
                else if hit_rect(&z.focus_pill, x, y) { 4 }
                else if hit_rect(&z.btn_stage, x, y) { 5 }
                else if hit_rect(&z.btn_menubar_style, x, y) { 6 }
                else if hit_rect(&z.display_card, x, y) { 7 }
                else if hit_rect(&z.sound_out_btn, x, y) { 16 }
                else if hit_rect(&z.sound_card, x, y) { 8 }
                else if hit_rect(&z.orb_theme, x, y) { 9 }
                else if hit_rect(&z.orb_icons, x, y) { 10 }
                else if hit_rect(&z.orb_spotlight, x, y) { 11 }
                else if hit_rect(&z.orb_glass, x, y) { 12 }
                else if hit_rect(&z.edit_pill, x, y) { 13 }
                else { -1 }
            } else {
                let z = compute_mac_zones(st.win_w as f32, st.win_h as f32, st.dpi_scale);
                if hit_rect(&z.row_wifi, x, y) { 0 }
                else if hit_rect(&z.row_bt, x, y) { 1 }
                else if hit_rect(&z.row_airdrop, x, y) { 2 }
                else if hit_rect(&z.focus_card, x, y) { 4 }
                else if hit_rect(&z.stage_card, x, y) { 5 }
                else if hit_rect(&z.mirror_card, x, y) { 6 }
                else if hit_rect(&z.display_card, x, y) { 7 }
                else if hit_rect(&z.sound_out_btn, x, y) { 16 }
                else if hit_rect(&z.sound_card, x, y) { 8 }
                else if hit_rect(&z.media_prev, x, y) { 17 }
                else if hit_rect(&z.media_play, x, y) { 14 }
                else if hit_rect(&z.media_next, x, y) { 15 }
                else if hit_rect(&z.media_card, x, y) { 9 }
                else { -1 }
            };

            if hz != st.hover_zone {
                st.hover_zone = hz;
                paint_control_center(hwnd, st, 1.0);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;

            // Handle in-place Sub-Pages (Wi-Fi, Bluetooth, Sound Output) — ZERO Windows Settings jump!
            if st.sub_page != SubPage::Main {
                let cnt = match st.sub_page {
                    SubPage::Wifi => st.wifi_networks.len(),
                    SubPage::Bluetooth => st.bt_devices.len(),
                    SubPage::SoundOutput => st.audio_devices.len(),
                    SubPage::Main => 0,
                };
                let z = compute_subpage_zones(st.win_w as f32, st.win_h as f32, st.dpi_scale, cnt, st.sub_page == SubPage::SoundOutput);
                if hit_rect(&z.back_btn, x, y) {
                    st.sub_page = SubPage::Main;
                    st.status_banner = None;
                    st.hover_zone = -1;
                    paint_control_center(hwnd, st, 1.0);
                    return LRESULT(0);
                }
                if !hit_rect(&z.outer, x, y) {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    return LRESULT(0);
                }
                let sw_exp = D2D_RECT_F {
                    left: z.toggle_sw.left - s(8.0, st.dpi_scale),
                    top: z.toggle_sw.top - s(6.0, st.dpi_scale),
                    right: z.toggle_sw.right + s(8.0, st.dpi_scale),
                    bottom: z.toggle_sw.bottom + s(6.0, st.dpi_scale),
                };
                match st.sub_page {
                    SubPage::Wifi => {
                        if hit_rect(&sw_exp, x, y) {
                            let target = !st.snapshot.wifi_radio_on;
                            st.snapshot.wifi_radio_on = target;
                            st.status_banner = Some(if target { "Turning Wi-Fi On…".into() } else { "Turning Wi-Fi Off…".into() });
                            if !target {
                                st.snapshot.wifi_connected = false;
                                st.wifi_networks.clear();
                            }
                            paint_control_center(hwnd, st, 1.0);
                            std::thread::spawn(move || { let _ = set_wifi_radio(target); });
                            let _ = SetTimer(hwnd, TIMER_CC_REFRESH, 1100, None);
                        } else if let Some(ri) = z.rows.iter().position(|r| hit_rect(r, x, y)) {
                            if let Some(net) = st.wifi_networks.get(ri).cloned() {
                                if net.connected {
                                    st.status_banner = Some(format!("Disconnecting {}…", net.ssid));
                                    paint_control_center(hwnd, st, 1.0);
                                    std::thread::spawn(|| { let _ = disconnect_wifi_network(); });
                                } else {
                                    let name = if !net.profile_name.is_empty() { net.profile_name.clone() } else { net.ssid.clone() };
                                    let has_p = net.has_profile;
                                    st.status_banner = Some(format!("Connecting to {}…", net.ssid));
                                    paint_control_center(hwnd, st, 1.0);
                                    std::thread::spawn(move || { let _ = connect_wifi_network(&name, has_p); });
                                }
                                let _ = SetTimer(hwnd, TIMER_CC_REFRESH, 1400, None);
                            }
                        } else if hit_rect(&z.footer_btn, x, y) {
                            st.status_banner = Some("Scanning networks…".into());
                            paint_control_center(hwnd, st, 1.0);
                            std::thread::spawn(|| { let _ = trigger_wifi_scan(); });
                            let _ = SetTimer(hwnd, TIMER_CC_REFRESH, 1200, None);
                        }
                    }
                    SubPage::Bluetooth => {
                        if hit_rect(&sw_exp, x, y) {
                            let target = !st.snapshot.bt_radio_on;
                            st.snapshot.bt_radio_on = target;
                            st.status_banner = Some(if target { "Turning Bluetooth On…".into() } else { "Turning Bluetooth Off…".into() });
                            if !target {
                                st.bt_devices.clear();
                                st.snapshot.bt_connected_count = 0;
                            }
                            paint_control_center(hwnd, st, 1.0);
                            std::thread::spawn(move || { let _ = set_bluetooth_radio(target); });
                            let _ = SetTimer(hwnd, TIMER_CC_REFRESH, 1100, None);
                        } else if let Some(ri) = z.rows.iter().position(|r| hit_rect(r, x, y)) {
                            if let Some(dev) = st.bt_devices.get(ri).cloned() {
                                let target_conn = !dev.connected;
                                let addr = dev.address;
                                st.status_banner = Some(if target_conn {
                                    format!("Connecting {}…", truncate_cc(&dev.name, 16))
                                } else {
                                    format!("Disconnecting {}…", truncate_cc(&dev.name, 16))
                                });
                                paint_control_center(hwnd, st, 1.0);
                                std::thread::spawn(move || { let _ = set_bluetooth_device_connected(addr, target_conn); });
                                let _ = SetTimer(hwnd, TIMER_CC_REFRESH, 1500, None);
                            }
                        } else if hit_rect(&z.footer_btn, x, y) {
                            st.status_banner = Some("Refreshing devices…".into());
                            paint_control_center(hwnd, st, 1.0);
                            let _ = SetTimer(hwnd, TIMER_CC_REFRESH, 280, None);
                        }
                    }
                    SubPage::SoundOutput => {
                        let s_exp = D2D_RECT_F {
                            left: z.sound_track.left - s(4.0, st.dpi_scale),
                            top: z.sound_track.top - s(6.0, st.dpi_scale),
                            right: z.sound_track.right + s(4.0, st.dpi_scale),
                            bottom: z.sound_track.bottom + s(6.0, st.dpi_scale),
                        };
                        if hit_rect(&z.sound_mute, x, y) {
                            st.snapshot.volume_muted = toggle_master_mute();
                            paint_control_center(hwnd, st, 1.0);
                        } else if hit_rect(&s_exp, x, y) {
                            st.dragging = DragSlider::Sound;
                            let _ = SetCapture(hwnd);
                            update_slider_from_x(st, DragSlider::Sound, x);
                            paint_control_center(hwnd, st, 1.0);
                        } else if let Some(ri) = z.rows.iter().position(|r| hit_rect(r, x, y)) {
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
                                paint_control_center(hwnd, st, 1.0);
                            }
                        } else if hit_rect(&z.footer_btn, x, y) {
                            refresh_subpage_data(st);
                            paint_control_center(hwnd, st, 1.0);
                        }
                    }
                    SubPage::Main => {}
                }
                return LRESULT(0);
            }

            // Main Control Center interactions
            if st.config.control_center_style == CC_STYLE_TAHOE_MODULAR {
                let z = compute_tahoe_zones(st.win_w as f32, st.dpi_scale);
                if hit_rect(&z.wifi_orb, x, y) {
                    // Direct 1-click real Windows Wi-Fi Radio toggle!
                    let target = !st.snapshot.wifi_radio_on;
                    st.snapshot.wifi_radio_on = target;
                    if !target {
                        st.snapshot.wifi_connected = false;
                        st.snapshot.wifi_ssid = "Off".into();
                    }
                    paint_control_center(hwnd, st, 1.0);
                    std::thread::spawn(move || { let _ = set_wifi_radio(target); });
                    let _ = SetTimer(hwnd, TIMER_CC_REFRESH, 1100, None);
                } else if hit_rect(&z.wifi_pill, x, y) {
                    // Open in-place Wi-Fi network selector sub-page!
                    st.sub_page = SubPage::Wifi;
                    st.hover_zone = -1;
                    refresh_subpage_data(st);
                    paint_control_center(hwnd, st, 1.0);
                } else if hit_rect(&z.btn_bt, x, y) {
                    // Open in-place Bluetooth sub-page with toggle + real paired devices!
                    st.sub_page = SubPage::Bluetooth;
                    st.hover_zone = -1;
                    refresh_subpage_data(st);
                    paint_control_center(hwnd, st, 1.0);
                } else if hit_rect(&z.btn_airdrop, x, y) {
                    dispatch_host_action(HOST_ACTION_TOGGLE_WINDOWS, 0);
                } else if hit_rect(&z.media_prev, x, y) {
                    send_media_prev();
                } else if hit_rect(&z.media_play, x, y) {
                    st.media_playing = !st.media_playing;
                    send_media_play_pause();
                    paint_control_center(hwnd, st, 1.0);
                } else if hit_rect(&z.media_next, x, y) {
                    send_media_next();
                } else if hit_rect(&z.focus_pill, x, y) {
                    dispatch_host_action(HOST_ACTION_TOGGLE_FOCUS, 0);
                } else if hit_rect(&z.btn_stage, x, y) {
                    dispatch_host_action(HOST_ACTION_TOGGLE_STAGE_MANAGER, 0);
                } else if hit_rect(&z.btn_menubar_style, x, y) {
                    dispatch_host_action(HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT, 0);
                } else if hit_rect(&z.display_card, x, y) {
                    st.dragging = DragSlider::Display;
                    let _ = SetCapture(hwnd);
                    update_slider_from_x(st, DragSlider::Display, x);
                    paint_control_center(hwnd, st, 1.0);
                } else if hit_rect(&z.sound_mute, x, y) {
                    st.snapshot.volume_muted = toggle_master_mute();
                    paint_control_center(hwnd, st, 1.0);
                } else if hit_rect(&z.sound_out_btn, x, y) {
                    // Open in-place Sound Output switcher sub-page (NOT Windows Settings!)
                    st.sub_page = SubPage::SoundOutput;
                    st.hover_zone = -1;
                    refresh_subpage_data(st);
                    paint_control_center(hwnd, st, 1.0);
                } else if hit_rect(&z.sound_card, x, y) {
                    st.dragging = DragSlider::Sound;
                    let _ = SetCapture(hwnd);
                    update_slider_from_x(st, DragSlider::Sound, x);
                    paint_control_center(hwnd, st, 1.0);
                } else if hit_rect(&z.orb_theme, x, y) {
                    dispatch_host_action(HOST_ACTION_TOGGLE_THEME, 0);
                } else if hit_rect(&z.orb_icons, x, y) {
                    dispatch_host_action(HOST_ACTION_CYCLE_ICON_STYLE, 0);
                } else if hit_rect(&z.orb_spotlight, x, y) {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    dispatch_host_action(HOST_ACTION_OPEN_SPOTLIGHT, 0);
                } else if hit_rect(&z.orb_glass, x, y) {
                    dispatch_host_action(HOST_ACTION_CYCLE_PRESET, 1);
                } else if hit_rect(&z.edit_pill, x, y) {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    dispatch_host_action(HOST_ACTION_OPEN_STUDIO, 0);
                } else {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
            } else {
                let z = compute_mac_zones(st.win_w as f32, st.win_h as f32, st.dpi_scale);
                if hit_rect(&z.orb_wifi, x, y) {
                    let target = !st.snapshot.wifi_radio_on;
                    st.snapshot.wifi_radio_on = target;
                    if !target {
                        st.snapshot.wifi_connected = false;
                        st.snapshot.wifi_ssid = "Off".into();
                    }
                    paint_control_center(hwnd, st, 1.0);
                    std::thread::spawn(move || { let _ = set_wifi_radio(target); });
                    let _ = SetTimer(hwnd, TIMER_CC_REFRESH, 1100, None);
                } else if hit_rect(&z.row_wifi, x, y) {
                    st.sub_page = SubPage::Wifi;
                    st.hover_zone = -1;
                    refresh_subpage_data(st);
                    paint_control_center(hwnd, st, 1.0);
                } else if hit_rect(&z.orb_bt, x, y) {
                    let target = !st.snapshot.bt_radio_on;
                    st.snapshot.bt_radio_on = target;
                    if !target {
                        st.snapshot.bt_connected_count = 0;
                    }
                    paint_control_center(hwnd, st, 1.0);
                    std::thread::spawn(move || { let _ = set_bluetooth_radio(target); });
                    let _ = SetTimer(hwnd, TIMER_CC_REFRESH, 1100, None);
                } else if hit_rect(&z.row_bt, x, y) {
                    st.sub_page = SubPage::Bluetooth;
                    st.hover_zone = -1;
                    refresh_subpage_data(st);
                    paint_control_center(hwnd, st, 1.0);
                } else if hit_rect(&z.row_airdrop, x, y) {
                    dispatch_host_action(HOST_ACTION_CYCLE_PRESET, 1);
                } else if hit_rect(&z.focus_card, x, y) {
                    dispatch_host_action(HOST_ACTION_TOGGLE_FOCUS, 0);
                } else if hit_rect(&z.stage_card, x, y) {
                    dispatch_host_action(HOST_ACTION_TOGGLE_STAGE_MANAGER, 0);
                } else if hit_rect(&z.mirror_card, x, y) {
                    dispatch_host_action(HOST_ACTION_TOGGLE_MENUBAR_TRANSPARENT, 0);
                } else if hit_rect(&z.display_card, x, y) {
                    st.dragging = DragSlider::Display;
                    let _ = SetCapture(hwnd);
                    update_slider_from_x(st, DragSlider::Display, x);
                    paint_control_center(hwnd, st, 1.0);
                } else if hit_rect(&z.sound_mute_btn, x, y) {
                    st.snapshot.volume_muted = toggle_master_mute();
                    paint_control_center(hwnd, st, 1.0);
                } else if hit_rect(&z.sound_out_btn, x, y) {
                    st.sub_page = SubPage::SoundOutput;
                    st.hover_zone = -1;
                    refresh_subpage_data(st);
                    paint_control_center(hwnd, st, 1.0);
                } else if hit_rect(&z.sound_card, x, y) {
                    st.dragging = DragSlider::Sound;
                    let _ = SetCapture(hwnd);
                    update_slider_from_x(st, DragSlider::Sound, x);
                    paint_control_center(hwnd, st, 1.0);
                } else if hit_rect(&z.media_prev, x, y) {
                    send_media_prev();
                } else if hit_rect(&z.media_play, x, y) {
                    st.media_playing = !st.media_playing;
                    send_media_play_pause();
                    paint_control_center(hwnd, st, 1.0);
                } else if hit_rect(&z.media_next, x, y) {
                    send_media_next();
                } else if !hit_rect(&z.outer, x, y) {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if st.dragging != DragSlider::None {
                st.dragging = DragSlider::None;
                let _ = ReleaseCapture();
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
