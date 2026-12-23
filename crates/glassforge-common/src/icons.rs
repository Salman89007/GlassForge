use std::mem::size_of;

use windows::core::PCWSTR;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_BEZIER_SEGMENT, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW,
    D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP, D2D_POINT_2F, D2D_RECT_F,
    D2D_SIZE_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Brush, ID2D1SolidColorBrush, D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_LARGE, D2D1_ARC_SIZE_SMALL,
    D2D1_CAP_STYLE_ROUND, D2D1_ELLIPSE, D2D1_LINE_JOIN_ROUND, D2D1_ROUNDED_RECT,
    D2D1_STROKE_STYLE_PROPERTIES, D2D1_SWEEP_DIRECTION_CLOCKWISE,
};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::UI::Controls::{IImageList, ILD_TRANSPARENT};
use windows::Win32::UI::Shell::{
    SHGetFileInfoW, SHGetImageList, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_SYSICONINDEX,
    SHGFI_USEFILEATTRIBUTES, SHIL_EXTRALARGE,
};
use windows::Win32::UI::WindowsAndMessaging::DestroyIcon;

use crate::graphics::{extract_hicon_bgra, GlassCanvas};
use crate::{ICON_STYLE_CLEAR, ICON_STYLE_DARK, ICON_STYLE_DEFAULT, ICON_STYLE_TINTED};

/// Creates a rounded-cap, rounded-join Direct2D stroke style so every vector icon looks crisp and organic.
fn round_stroke(canvas: &GlassCanvas) -> Option<windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle> {
    let props = D2D1_STROKE_STYLE_PROPERTIES {
        startCap: D2D1_CAP_STYLE_ROUND,
        endCap: D2D1_CAP_STYLE_ROUND,
        lineJoin: D2D1_LINE_JOIN_ROUND,
        ..Default::default()
    };
    unsafe { canvas.d2d_factory.CreateStrokeStyle(&props, None).ok() }
}

/// Draws the authentic macOS Apple silhouette (smooth cubic Bezier body + angled leaf) centered at `(cx, cy)`.
pub fn draw_apple_logo(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    size: f32,
    brush: &ID2D1SolidColorBrush,
) {
    let u = size / 24.0;
    let p = |x: f32, y: f32| D2D_POINT_2F {
        x: cx + (x - 12.0) * u,
        y: cy + (y - 12.2) * u,
    };
    unsafe {
        if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = path.Open() {
                // Main apple body silhouette (normalized 0..24 coordinate grid)
                sink.BeginFigure(p(16.95, 13.05), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(16.92, 10.65),
                    point2: p(18.92, 9.48),
                    point3: p(19.01, 9.42),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(17.88, 7.78),
                    point2: p(16.13, 7.56),
                    point3: p(15.51, 7.49),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(14.03, 7.34),
                    point2: p(12.60, 8.37),
                    point3: p(11.84, 8.37),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(11.08, 8.37),
                    point2: p(9.92, 7.51),
                    point3: p(8.67, 7.54),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(7.05, 7.56),
                    point2: p(5.55, 8.49),
                    point3: p(4.72, 9.95),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(3.01, 12.90),
                    point2: p(4.29, 17.27),
                    point3: p(5.93, 19.65),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(6.74, 20.82),
                    point2: p(7.70, 22.13),
                    point3: p(8.96, 22.08),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(10.18, 22.03),
                    point2: p(10.64, 21.29),
                    point3: p(12.11, 21.29),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(13.57, 21.29),
                    point2: p(13.99, 22.08),
                    point3: p(15.27, 22.05),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(16.58, 22.03),
                    point2: p(17.41, 20.86),
                    point3: p(18.21, 19.68),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(19.14, 18.32),
                    point2: p(19.52, 16.99),
                    point3: p(19.54, 16.92),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(19.51, 16.90),
                    point2: p(16.98, 15.93),
                    point3: p(16.95, 13.05),
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);

                // Iconic angled Apple leaf on top
                sink.BeginFigure(p(14.58, 5.78), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(15.25, 4.97),
                    point2: p(15.70, 3.85),
                    point3: p(15.57, 2.72),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(14.60, 2.76),
                    point2: p(13.42, 3.37),
                    point3: p(12.73, 4.18),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(12.12, 4.89),
                    point2: p(11.58, 6.03),
                    point3: p(11.73, 7.13),
                });
                sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: p(12.81, 7.21),
                    point2: p(13.91, 6.58),
                    point3: p(14.58, 5.78),
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);

                let _ = sink.Close();
                canvas.rt.FillGeometry(&path, brush, None);
            }
        }
    }
}

/// Draws authentic macOS smooth circular 3-arc Wi-Fi waves + base dot.
pub fn draw_wifi_arcs(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    size: f32,
    brush: &ID2D1SolidColorBrush,
    stroke_w: f32,
) {
    draw_wifi_signal(canvas, cx, cy, size, 100, true, brush, brush, stroke_w);
}

/// Draws Wi-Fi arcs reflecting real signal strength (`0..=100`) and ON/OFF state (with macOS slash when off).
#[allow(clippy::too_many_arguments)]
pub fn draw_wifi_signal(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    size: f32,
    signal_pct: u32,
    enabled: bool,
    active_brush: &ID2D1SolidColorBrush,
    dim_brush: &ID2D1SolidColorBrush,
    stroke_w: f32,
) {
    let style = round_stroke(canvas);
    let base_y = cy + size * 0.34;
    let dot_r = (size * 0.095).max(1.2);
    let bars = if !enabled {
        0
    } else if signal_pct >= 68 {
        3
    } else if signal_pct >= 34 {
        2
    } else {
        1
    };
    unsafe {
        canvas.rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: cx, y: base_y },
                radiusX: dot_r,
                radiusY: dot_r,
            },
            if enabled { active_brush } else { dim_brush },
        );

        let angle = 44.0_f32.to_radians();
        for (idx, frac) in [0.27_f32, 0.48, 0.69].iter().enumerate() {
            let rad = size * *frac;
            let dx = rad * angle.sin();
            let dy = rad * angle.cos();
            let start = D2D_POINT_2F {
                x: cx - dx,
                y: base_y - dy,
            };
            let end = D2D_POINT_2F {
                x: cx + dx,
                y: base_y - dy,
            };
            if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = path.Open() {
                    sink.BeginFigure(start, D2D1_FIGURE_BEGIN_HOLLOW);
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: end,
                        size: D2D_SIZE_F {
                            width: rad,
                            height: rad,
                        },
                        rotationAngle: 0.0,
                        sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                        arcSize: D2D1_ARC_SIZE_SMALL,
                    });
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    let br = if idx < bars { active_brush } else { dim_brush };
                    canvas.rt.DrawGeometry(&path, br, stroke_w, style.as_ref());
                }
            }
        }
        if !enabled {
            let half = size * 0.44;
            canvas.rt.DrawLine(
                D2D_POINT_2F { x: cx - half, y: cy - half * 0.72 },
                D2D_POINT_2F { x: cx + half, y: cy + half * 0.78 },
                active_brush,
                stroke_w * 1.05,
                style.as_ref(),
            );
        }
    }
}

/// Draws a crisp small padlock glyph for secured Wi-Fi networks.
pub fn draw_padlock_icon(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    size: f32,
    brush: &ID2D1SolidColorBrush,
    stroke_w: f32,
) {
    let bw = size * 0.66;
    let bh = size * 0.46;
    let body = D2D1_ROUNDED_RECT {
        rect: D2D_RECT_F {
            left: cx - bw * 0.5,
            top: cy - bh * 0.10,
            right: cx + bw * 0.5,
            bottom: cy + bh * 0.90,
        },
        radiusX: size * 0.12,
        radiusY: size * 0.12,
    };
    let sh_r = bw * 0.30;
    unsafe {
        canvas.rt.FillRoundedRectangle(&body, brush);
        if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = path.Open() {
                let top_y = body.rect.top;
                sink.BeginFigure(D2D_POINT_2F { x: cx - sh_r, y: top_y }, D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddLine(D2D_POINT_2F { x: cx - sh_r, y: top_y - sh_r * 0.95 });
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: D2D_POINT_2F { x: cx + sh_r, y: top_y - sh_r * 0.95 },
                    size: D2D_SIZE_F { width: sh_r, height: sh_r },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
                sink.AddLine(D2D_POINT_2F { x: cx + sh_r, y: top_y });
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                let _ = sink.Close();
                canvas.rt.DrawGeometry(&path, brush, stroke_w, None);
            }
        }
    }
}

/// Draws a crisp macOS Headphones glyph for Bluetooth/Audio devices.
pub fn draw_headphones_icon(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    size: f32,
    brush: &ID2D1SolidColorBrush,
    stroke_w: f32,
) {
    let style = round_stroke(canvas);
    let r = size * 0.36;
    let cup_w = size * 0.18;
    let cup_h = size * 0.34;
    unsafe {
        if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = path.Open() {
                sink.BeginFigure(D2D_POINT_2F { x: cx - r, y: cy + size * 0.04 }, D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: D2D_POINT_2F { x: cx + r, y: cy + size * 0.04 },
                    size: D2D_SIZE_F { width: r, height: r * 1.05 },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                let _ = sink.Close();
                canvas.rt.DrawGeometry(&path, brush, stroke_w, style.as_ref());
            }
        }
        for side in [-1.0_f32, 1.0] {
            let ex = cx + side * (r - cup_w * 0.2);
            let cup = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: ex - cup_w * 0.5,
                    top: cy,
                    right: ex + cup_w * 0.5,
                    bottom: cy + cup_h,
                },
                radiusX: cup_w * 0.45,
                radiusY: cup_w * 0.45,
            };
            canvas.rt.FillRoundedRectangle(&cup, brush);
        }
    }
}

/// Draws a diagonal slash across a muted speaker icon.
pub fn draw_mute_slash(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    size: f32,
    brush: &ID2D1SolidColorBrush,
    stroke_w: f32,
) {
    let style = round_stroke(canvas);
    let half = size * 0.40;
    unsafe {
        canvas.rt.DrawLine(
            D2D_POINT_2F { x: cx - half, y: cy - half * 0.85 },
            D2D_POINT_2F { x: cx + half, y: cy + half * 0.85 },
            brush,
            stroke_w,
            style.as_ref(),
        );
    }
}

/// Draws a macOS 26 Tahoe Liquid Glass horizontal slider (`frame_11m35s.png`):
/// thin translucent bar, crisp white active track fill, and rounded pill white thumb handle.
#[allow(clippy::too_many_arguments)]
pub fn draw_tahoe_pill_slider(
    canvas: &GlassCanvas,
    track_area: D2D_RECT_F,
    frac: f32,
    is_dark: bool,
    dpi: f32,
    muted: bool,
) {
    let cy = (track_area.top + track_area.bottom) * 0.5;
    let bar_h = (5.0 * dpi).round().max(4.0);
    let bar_r = bar_h * 0.5;
    let thumb_w = (24.0 * dpi).round();
    let thumb_h = (15.0 * dpi).round();
    let thumb_r = thumb_h * 0.5;

    let left = track_area.left;
    let right = track_area.right;
    let bar_rc = D2D_RECT_F {
        left,
        top: cy - bar_h * 0.5,
        right,
        bottom: cy + bar_h * 0.5,
    };

    let trough_c = if is_dark { (1.0, 1.0, 1.0, 0.22) } else { (0.0, 0.0, 0.0, 0.14) };
    let rim_c = if is_dark { (1.0, 1.0, 1.0, 0.25) } else { (0.0, 0.0, 0.0, 0.14) };

    if let (Ok(trough_b), Ok(white_b), Ok(rim_b), Ok(sh_b)) = (
        canvas.solid_brush(trough_c.0, trough_c.1, trough_c.2, trough_c.3),
        canvas.solid_brush(1.0, 1.0, 1.0, if muted { 0.58 } else { 0.98 }),
        canvas.solid_brush(rim_c.0, rim_c.1, rim_c.2, rim_c.3),
        canvas.solid_brush(0.0, 0.0, 0.0, 0.16),
    ) {
        unsafe {
            // Unfilled glass trough
            canvas.rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: bar_rc, radiusX: bar_r, radiusY: bar_r },
                &trough_b,
            );

            let travel = (right - left - thumb_w).max(1.0);
            let f = frac.clamp(0.0, 1.0);
            let thumb_l = left + travel * f;
            let thumb_rc = D2D_RECT_F {
                left: thumb_l,
                top: cy - thumb_h * 0.5,
                right: thumb_l + thumb_w,
                bottom: cy + thumb_h * 0.5,
            };

            // Active filled bar up to thumb center
            let fill_r = (thumb_l + thumb_w * 0.5).clamp(left + bar_r, right);
            canvas.rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left, top: bar_rc.top, right: fill_r, bottom: bar_rc.bottom },
                    radiusX: bar_r,
                    radiusY: bar_r,
                },
                &white_b,
            );

            // Subtle thumb elevation shadow
            canvas.rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: thumb_rc.left,
                        top: thumb_rc.top + 1.2 * dpi,
                        right: thumb_rc.right,
                        bottom: thumb_rc.bottom + 1.6 * dpi,
                    },
                    radiusX: thumb_r,
                    radiusY: thumb_r,
                },
                &sh_b,
            );

            // Crisp Tahoe 26 horizontal pill white thumb
            canvas.rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: thumb_rc, radiusX: thumb_r, radiusY: thumb_r },
                &white_b,
            );
            canvas.rt.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: thumb_rc, radiusX: thumb_r, radiusY: thumb_r },
                &rim_b,
                0.85,
                None,
            );
        }
    }
}

/// Draws a crisp geometric Bluetooth rune centered at `(cx, cy)`.
pub fn draw_bluetooth_rune(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    size: f32,
    brush: &ID2D1SolidColorBrush,
    stroke_w: f32,
) {
    let style = round_stroke(canvas);
    let h = size * 0.44;
    let w = size * 0.27;
    unsafe {
        if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = path.Open() {
                sink.BeginFigure(D2D_POINT_2F { x: cx - w, y: cy - h * 0.45 }, D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddLine(D2D_POINT_2F { x: cx + w, y: cy + h * 0.45 });
                sink.AddLine(D2D_POINT_2F { x: cx, y: cy + h });
                sink.AddLine(D2D_POINT_2F { x: cx, y: cy - h });
                sink.AddLine(D2D_POINT_2F { x: cx + w, y: cy - h * 0.45 });
                sink.AddLine(D2D_POINT_2F { x: cx - w, y: cy + h * 0.45 });
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                let _ = sink.Close();
                canvas.rt.DrawGeometry(&path, brush, stroke_w, style.as_ref());
            }
        }
    }
}

/// Draws the authentic macOS AirDrop concentric circular arcs icon centered at `(cx, cy)`.
pub fn draw_airdrop_waves(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    size: f32,
    brush: &ID2D1SolidColorBrush,
    stroke_w: f32,
) {
    let style = round_stroke(canvas);
    let cy_off = cy + size * 0.04;
    unsafe {
        canvas.rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: cx, y: cy_off },
                radiusX: (size * 0.08).max(1.2),
                radiusY: (size * 0.08).max(1.2),
            },
            brush,
        );

        let gap_ang = 40.0_f32.to_radians();
        for frac in [0.21_f32, 0.34, 0.47] {
            let rad = size * frac;
            let dx = rad * gap_ang.sin();
            let dy = rad * gap_ang.cos();
            let start = D2D_POINT_2F {
                x: cx - dx,
                y: cy_off + dy,
            };
            let end = D2D_POINT_2F {
                x: cx + dx,
                y: cy_off + dy,
            };
            if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = path.Open() {
                    sink.BeginFigure(start, D2D1_FIGURE_BEGIN_HOLLOW);
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: end,
                        size: D2D_SIZE_F {
                            width: rad,
                            height: rad,
                        },
                        rotationAngle: 0.0,
                        sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                        arcSize: D2D1_ARC_SIZE_LARGE,
                    });
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    canvas.rt.DrawGeometry(&path, brush, stroke_w, style.as_ref());
                }
            }
        }
    }
}

/// Draws the authentic macOS horizontal rounded Battery Capsule + right terminal nub + level fill + charging bolt.
pub fn draw_battery_capsule(
    canvas: &GlassCanvas,
    left: f32,
    cy: f32,
    pct: u8,
    charging: bool,
    outline_brush: &ID2D1SolidColorBrush,
    fill_brush: &ID2D1SolidColorBrush,
    bolt_brush: &ID2D1SolidColorBrush,
    dpi: f32,
) {
    let bw = (22.0 * dpi).round();
    let bh = (11.5 * dpi).round();
    let rad = (3.2 * dpi).round();
    let top = (cy - bh * 0.5).round();
    let body = D2D_RECT_F {
        left,
        top,
        right: left + bw,
        bottom: top + bh,
    };

    unsafe {
        // Outer rounded shell
        let rr = D2D1_ROUNDED_RECT {
            rect: body,
            radiusX: rad,
            radiusY: rad,
        };
        canvas.rt.DrawRoundedRectangle(&rr, outline_brush, 1.15 * dpi, None);

        // Tiny right-hand battery terminal nub
        let nub_w = (1.8 * dpi).max(1.5);
        let nub_h = (4.2 * dpi).max(3.0);
        let nub = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: body.right + 1.0 * dpi,
                top: cy - nub_h * 0.5,
                right: body.right + 1.0 * dpi + nub_w,
                bottom: cy + nub_h * 0.5,
            },
            radiusX: 1.0 * dpi,
            radiusY: 1.0 * dpi,
        };
        canvas.rt.FillRoundedRectangle(&nub, outline_brush);

        // Inner fill bar scaled to battery percentage
        let pad = 2.0 * dpi;
        let max_fill_w = (bw - pad * 2.0).max(2.0);
        let fill_w = (max_fill_w * (pct.min(100) as f32 / 100.0)).max(2.0 * dpi);
        let fill_rc = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: body.left + pad,
                top: body.top + pad,
                right: body.left + pad + fill_w,
                bottom: body.bottom - pad,
            },
            radiusX: (rad - 1.3 * dpi).max(1.0),
            radiusY: (rad - 1.3 * dpi).max(1.0),
        };
        canvas.rt.FillRoundedRectangle(&fill_rc, fill_brush);

        // Crisp lightning bolt centered inside when plugged in / charging
        if charging {
            let bx = (body.left + body.right) * 0.5;
            let by = cy;
            let s = 3.6 * dpi;
            if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = path.Open() {
                    sink.BeginFigure(D2D_POINT_2F { x: bx + s * 0.15, y: by - s * 1.05 }, D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddLine(D2D_POINT_2F { x: bx - s * 0.75, y: by + s * 0.12 });
                    sink.AddLine(D2D_POINT_2F { x: bx - s * 0.05, y: by + s * 0.12 });
                    sink.AddLine(D2D_POINT_2F { x: bx - s * 0.22, y: by + s * 1.05 });
                    sink.AddLine(D2D_POINT_2F { x: bx + s * 0.78, y: by - s * 0.15 });
                    sink.AddLine(D2D_POINT_2F { x: bx + s * 0.05, y: by - s * 0.15 });
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    canvas.rt.FillGeometry(&path, bolt_brush, None);
                }
            }
        }
    }
}

/// Draws a crisp 8-ray macOS Display Brightness sun icon centered at `(cx, cy)`.
pub fn draw_sun_icon(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    size: f32,
    brush: &ID2D1SolidColorBrush,
    stroke_w: f32,
) {
    let style = round_stroke(canvas);
    let r_core = size * 0.21;
    let r_in = size * 0.32;
    let r_out = size * 0.46;
    unsafe {
        canvas.rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: cx, y: cy },
                radiusX: r_core,
                radiusY: r_core,
            },
            brush,
        );
        for i in 0..8 {
            let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
            let c = ang.cos();
            let s = ang.sin();
            canvas.rt.DrawLine(
                D2D_POINT_2F {
                    x: cx + c * r_in,
                    y: cy + s * r_in,
                },
                D2D_POINT_2F {
                    x: cx + c * r_out,
                    y: cy + s * r_out,
                },
                brush,
                stroke_w,
                style.as_ref(),
            );
        }
    }
}

/// Draws a crisp macOS Sound speaker cone + dynamic 0..3 curved sound wave arcs.
pub fn draw_speaker_icon(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    size: f32,
    level_pct: u32,
    brush: &ID2D1SolidColorBrush,
    stroke_w: f32,
) {
    let style = round_stroke(canvas);
    let sx = cx - size * 0.34;
    unsafe {
        if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = path.Open() {
                sink.BeginFigure(D2D_POINT_2F { x: sx, y: cy - size * 0.14 }, D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(D2D_POINT_2F { x: sx + size * 0.19, y: cy - size * 0.14 });
                sink.AddLine(D2D_POINT_2F { x: sx + size * 0.40, y: cy - size * 0.32 });
                sink.AddLine(D2D_POINT_2F { x: sx + size * 0.40, y: cy + size * 0.32 });
                sink.AddLine(D2D_POINT_2F { x: sx + size * 0.19, y: cy + size * 0.14 });
                sink.AddLine(D2D_POINT_2F { x: sx, y: cy + size * 0.14 });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
                canvas.rt.FillGeometry(&path, brush, None);
            }
        }

        let wave_origin_x = sx + size * 0.44;
        let waves = if level_pct == 0 {
            0
        } else if level_pct < 38 {
            1
        } else if level_pct < 74 {
            2
        } else {
            3
        };
        let ang = 42.0_f32.to_radians();
        for w_idx in 0..waves {
            let rad = size * (0.16 + w_idx as f32 * 0.13);
            let dx = rad * ang.cos();
            let dy = rad * ang.sin();
            if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = path.Open() {
                    sink.BeginFigure(
                        D2D_POINT_2F {
                            x: wave_origin_x + dx * 0.65,
                            y: cy - dy,
                        },
                        D2D1_FIGURE_BEGIN_HOLLOW,
                    );
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: D2D_POINT_2F {
                            x: wave_origin_x + dx * 0.65,
                            y: cy + dy,
                        },
                        size: D2D_SIZE_F {
                            width: rad,
                            height: rad,
                        },
                        rotationAngle: 0.0,
                        sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                        arcSize: D2D1_ARC_SIZE_SMALL,
                    });
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    canvas.rt.DrawGeometry(&path, brush, stroke_w, style.as_ref());
                }
            }
        }
    }
}

/// Draws a smooth macOS Focus crescent moon centered at `(cx, cy)`.
pub fn draw_moon_icon(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    size: f32,
    brush: &ID2D1SolidColorBrush,
) {
    let r = size * 0.42;
    let p_top = D2D_POINT_2F {
        x: cx + r * 0.14,
        y: cy - r * 0.96,
    };
    let p_bot = D2D_POINT_2F {
        x: cx + r * 0.88,
        y: cy + r * 0.36,
    };
    unsafe {
        if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = path.Open() {
                sink.BeginFigure(p_top, D2D1_FIGURE_BEGIN_FILLED);
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: p_bot,
                    size: D2D_SIZE_F { width: r, height: r },
                    rotationAngle: 0.0,
                    sweepDirection: windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_LARGE,
                });
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: p_top,
                    size: D2D_SIZE_F {
                        width: r * 0.78,
                        height: r * 0.78,
                    },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
                canvas.rt.FillGeometry(&path, brush, None);
            }
        }
    }
}

/// Draws the authentic macOS Stage Manager icon (3 stacked small left tiles + 1 main window right).
pub fn draw_stage_manager_icon(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    size: f32,
    brush: &ID2D1SolidColorBrush,
) {
    let half = size * 0.44;
    let left_w = size * 0.21;
    let left_h = size * 0.19;
    let gap = size * 0.09;
    let r_sm = (size * 0.05).max(1.0);
    unsafe {
        for i in 0..3 {
            let y0 = cy - half + i as f32 * (left_h + gap);
            canvas.rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: cx - half,
                        top: y0,
                        right: cx - half + left_w,
                        bottom: y0 + left_h,
                    },
                    radiusX: r_sm,
                    radiusY: r_sm,
                },
                brush,
            );
        }
        let main_r = (size * 0.11).max(2.0);
        canvas.rt.FillRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: cx - half + left_w + gap * 1.15,
                    top: cy - half + size * 0.04,
                    right: cx + half,
                    bottom: cy + half - size * 0.04,
                },
                radiusX: main_r,
                radiusY: main_r,
            },
            brush,
        );
    }
}

/// Draws the authentic macOS Screen Mirroring icon (two overlapping rounded displays).
pub fn draw_screen_mirror_icon(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    size: f32,
    brush: &ID2D1SolidColorBrush,
    stroke_w: f32,
) {
    let rw = size * 0.54;
    let rh = size * 0.40;
    let rad = (size * 0.09).max(1.5);
    let back = D2D1_ROUNDED_RECT {
        rect: D2D_RECT_F {
            left: cx - size * 0.42,
            top: cy - size * 0.34,
            right: cx - size * 0.42 + rw,
            bottom: cy - size * 0.34 + rh,
        },
        radiusX: rad,
        radiusY: rad,
    };
    let front = D2D1_ROUNDED_RECT {
        rect: D2D_RECT_F {
            left: cx - size * 0.14,
            top: cy - size * 0.08,
            right: cx - size * 0.14 + rw,
            bottom: cy - size * 0.08 + rh,
        },
        radiusX: rad,
        radiusY: rad,
    };
    unsafe {
        canvas.rt.DrawRoundedRectangle(&back, brush, stroke_w, None);
        canvas.rt.DrawRoundedRectangle(&front, brush, stroke_w, None);
    }
}

/// Draws a crisp Spotlight magnifying glass centered at `(cx, cy)`.
pub fn draw_magnifying_glass(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    size: f32,
    brush: &ID2D1SolidColorBrush,
    stroke_w: f32,
) {
    let style = round_stroke(canvas);
    let r = size * 0.30;
    let ox = cx - size * 0.08;
    let oy = cy - size * 0.08;
    unsafe {
        canvas.rt.DrawEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: ox, y: oy },
                radiusX: r,
                radiusY: r,
            },
            brush,
            stroke_w,
            None,
        );
        let d0 = r * 0.72;
        let d1 = r * 1.48;
        canvas.rt.DrawLine(
            D2D_POINT_2F { x: ox + d0, y: oy + d0 },
            D2D_POINT_2F { x: ox + d1, y: oy + d1 },
            brush,
            stroke_w * 1.12,
            style.as_ref(),
        );
    }
}

/// Draws the authentic macOS Control Center dual horizontal toggle icon centered at `(cx, cy)`.
pub fn draw_control_center_icon(
    canvas: &GlassCanvas,
    cx: f32,
    cy: f32,
    dpi: f32,
    brush: &ID2D1SolidColorBrush,
) {
    let pill_w = (12.8 * dpi).round();
    let pill_h = (5.0 * dpi).round();
    let gap = (1.3 * dpi).round();
    let top_pill = D2D1_ROUNDED_RECT {
        rect: D2D_RECT_F {
            left: cx - pill_w * 0.5,
            top: cy - pill_h - gap,
            right: cx + pill_w * 0.5,
            bottom: cy - gap,
        },
        radiusX: pill_h * 0.5,
        radiusY: pill_h * 0.5,
    };
    let bot_pill = D2D1_ROUNDED_RECT {
        rect: D2D_RECT_F {
            left: cx - pill_w * 0.5,
            top: cy + gap,
            right: cx + pill_w * 0.5,
            bottom: cy + pill_h + gap,
        },
        radiusX: pill_h * 0.5,
        radiusY: pill_h * 0.5,
    };
    unsafe {
        canvas.rt.DrawRoundedRectangle(&top_pill, brush, 1.2 * dpi, None);
        canvas.rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F {
                    x: top_pill.rect.right - pill_h * 0.5,
                    y: (top_pill.rect.top + top_pill.rect.bottom) * 0.5,
                },
                radiusX: pill_h * 0.48,
                radiusY: pill_h * 0.48,
            },
            brush,
        );
        canvas.rt.DrawRoundedRectangle(&bot_pill, brush, 1.2 * dpi, None);
        canvas.rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F {
                    x: bot_pill.rect.left + pill_h * 0.5,
                    y: (bot_pill.rect.top + bot_pill.rect.bottom) * 0.5,
                },
                radiusX: pill_h * 0.48,
                radiusY: pill_h * 0.48,
            },
            brush,
        );
    }
}

/// Draws the iridescent luminous macOS Siri / Apple Intelligence orb in the Menu Bar (`04:50`).
pub fn draw_siri_orb(canvas: &GlassCanvas, cx: f32, cy: f32, radius: f32) {
    let stops = [
        D2D1_GRADIENT_STOP {
            position: 0.0,
            color: D2D1_COLOR_F { r: 0.25, g: 0.85, b: 1.0, a: 0.96 },
        },
        D2D1_GRADIENT_STOP {
            position: 0.45,
            color: D2D1_COLOR_F { r: 0.35, g: 0.42, b: 0.98, a: 0.96 },
        },
        D2D1_GRADIENT_STOP {
            position: 0.80,
            color: D2D1_COLOR_F { r: 0.88, g: 0.30, b: 0.78, a: 0.96 },
        },
        D2D1_GRADIENT_STOP {
            position: 1.0,
            color: D2D1_COLOR_F { r: 1.0, g: 0.52, b: 0.48, a: 0.95 },
        },
    ];
    let el = D2D1_ELLIPSE {
        point: D2D_POINT_2F { x: cx, y: cy },
        radiusX: radius,
        radiusY: radius,
    };
    if let Ok(grad) = canvas.linear_gradient(
        D2D_POINT_2F { x: cx - radius, y: cy - radius },
        D2D_POINT_2F { x: cx + radius, y: cy + radius },
        &stops,
    ) {
        unsafe {
            canvas.rt.FillEllipse(&el, &grad);
        }
    }
    if let Ok(glow) = canvas.solid_brush(1.0, 1.0, 1.0, 0.55) {
        unsafe {
            canvas.rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F {
                        x: cx - radius * 0.22,
                        y: cy - radius * 0.24,
                    },
                    radiusX: radius * 0.42,
                    radiusY: radius * 0.30,
                },
                &glow,
            );
            canvas.rt.DrawEllipse(&el, &glow, 0.8, None);
        }
    }
}

/// Draws the shared macOS 26 Tahoe Liquid Glass squircle base for any icon style:
/// - `ICON_STYLE_DEFAULT`: subtle satin silver-grey / frosted neutral squircle ("Unified Squircle Container" like Chrome in `dock_06m45s.png`)
/// - `ICON_STYLE_DARK`: deep obsidian gradient squircle (`dock_05m35s.png`)
/// - `ICON_STYLE_CLEAR`: crystal-clear translucent Liquid Glass squircle with crisp diagonal catchlight bevel (`dock_05m55s.png` / `dock_05m50s.png`)
/// - `ICON_STYLE_TINTED`: deep translucent accent-tinted crystal squircle (`dock_06m05s.png`)
#[allow(clippy::too_many_arguments)]
pub fn draw_tahoe_icon_squircle_base(
    canvas: &GlassCanvas,
    rect: D2D_RECT_F,
    radius: f32,
    style: u32,
    accent_rgb: (u8, u8, u8),
    is_dark: bool,
    hovered: bool,
) {
    let rr = D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius };
    let ar = accent_rgb.0 as f32 / 255.0;
    let ag = accent_rgb.1 as f32 / 255.0;
    let ab = accent_rgb.2 as f32 / 255.0;

    let (top_c, bot_c) = match style {
        ICON_STYLE_DARK => (
            D2D1_COLOR_F { r: 0.17, g: 0.18, b: 0.21, a: if hovered { 0.99 } else { 0.96 } },
            D2D1_COLOR_F { r: 0.07, g: 0.08, b: 0.10, a: if hovered { 0.99 } else { 0.96 } },
        ),
        ICON_STYLE_CLEAR => {
            if is_dark {
                (
                    D2D1_COLOR_F { r: 0.15, g: 0.19, b: 0.26, a: if hovered { 0.56 } else { 0.44 } },
                    D2D1_COLOR_F { r: 0.06, g: 0.09, b: 0.14, a: if hovered { 0.62 } else { 0.50 } },
                )
            } else {
                (
                    D2D1_COLOR_F { r: 0.94, g: 0.97, b: 1.0, a: if hovered { 0.34 } else { 0.24 } },
                    D2D1_COLOR_F { r: 0.78, g: 0.87, b: 0.96, a: if hovered { 0.30 } else { 0.20 } },
                )
            }
        }
        ICON_STYLE_TINTED => (
            D2D1_COLOR_F {
                r: ar * 0.34 + 0.04,
                g: ag * 0.38 + 0.05,
                b: ab * 0.46 + 0.08,
                a: if hovered { 0.84 } else { 0.74 },
            },
            D2D1_COLOR_F {
                r: ar * 0.16 + 0.02,
                g: ag * 0.20 + 0.03,
                b: ab * 0.28 + 0.05,
                a: if hovered { 0.90 } else { 0.82 },
            },
        ),
        _ => (
            // Unified macOS 26 Tahoe neutral satin squircle for 3rd-party icons (`dock_06m45s.png` Chrome!)
            D2D1_COLOR_F { r: 0.66, g: 0.69, b: 0.73, a: if hovered { 0.96 } else { 0.90 } },
            D2D1_COLOR_F { r: 0.48, g: 0.51, b: 0.56, a: if hovered { 0.96 } else { 0.90 } },
        ),
    };

    let stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: top_c },
        D2D1_GRADIENT_STOP { position: 1.0, color: bot_c },
    ];
    if let Ok(bg) = canvas.vertical_gradient(rect.top, rect.bottom, &stops) {
        unsafe { canvas.rt.FillRoundedRectangle(&rr, &bg); }
    }

    // Top Liquid Glass specular dome sheen
    let sheen_a = match style {
        ICON_STYLE_CLEAR => if is_dark { 0.26 } else { 0.34 },
        ICON_STYLE_TINTED => 0.24,
        ICON_STYLE_DARK => 0.14,
        _ => 0.22,
    };
    let sheen_stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: sheen_a } },
        D2D1_GRADIENT_STOP { position: 0.44, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 0.0 } },
    ];
    if let Ok(sh) = canvas.vertical_gradient(rect.top, rect.bottom, &sheen_stops) {
        unsafe { canvas.rt.FillRoundedRectangle(&rr, &sh); }
    }

    // Crisp macOS 26 Tahoe diagonal Liquid Glass specular bevel rim (`dock_05m55s.png`, `dock_06m05s.png`)
    let (r_hi, r_mid, r_lo) = match style {
        ICON_STYLE_CLEAR => (if hovered { 0.92 } else { 0.78 }, 0.22, if hovered { 0.72 } else { 0.56 }),
        ICON_STYLE_TINTED => (0.72, 0.18, 0.48),
        ICON_STYLE_DARK => (0.36, 0.10, 0.22),
        _ => (0.64, 0.18, 0.36),
    };
    let rim_stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: r_hi } },
        D2D1_GRADIENT_STOP { position: 0.48, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: r_mid } },
        D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.94, g: 0.98, b: 1.0, a: r_lo } },
    ];
    let rim_rr = D2D1_ROUNDED_RECT {
        rect: D2D_RECT_F { left: rect.left + 0.6, top: rect.top + 0.6, right: rect.right - 0.6, bottom: rect.bottom - 0.6 },
        radiusX: (radius - 0.6).max(1.0),
        radiusY: (radius - 0.6).max(1.0),
    };
    if let Ok(rg) = canvas.linear_gradient(
        D2D_POINT_2F { x: rect.left, y: rect.top },
        D2D_POINT_2F { x: rect.right, y: rect.bottom },
        &rim_stops,
    ) {
        unsafe { canvas.rt.DrawRoundedRectangle(&rim_rr, &rg, 1.1, None); }
    }
}

/// Draws the macOS 26 Tahoe Finder squircle (default style wrapper).
pub fn draw_finder_squircle(canvas: &GlassCanvas, rect: D2D_RECT_F, radius: f32, dpi: f32) {
    draw_finder_squircle_styled(canvas, rect, radius, dpi, ICON_STYLE_DEFAULT, (0, 122, 255), false);
}

/// Draws the authentic macOS 26 Tahoe Finder squircle across all 4 official Tahoe icon styles
/// (`frame_21m05s.png` Default, `dock_05m35s.png` Dark, `dock_05m55s.png` Clear, `dock_06m05s.png` Tinted).
#[allow(clippy::too_many_arguments)]
pub fn draw_finder_squircle_styled(
    canvas: &GlassCanvas,
    rect: D2D_RECT_F,
    radius: f32,
    dpi: f32,
    style: u32,
    accent_rgb: (u8, u8, u8),
    is_dark: bool,
) {
    let w = rect.right - rect.left;
    let h = rect.bottom - rect.top;
    let rr = D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius };
    let px = |t: f32| rect.left + w * t;
    let py = |t: f32| rect.top + h * t;

    if style == ICON_STYLE_CLEAR || style == ICON_STYLE_TINTED {
        draw_tahoe_icon_squircle_base(canvas, rect, radius, style, accent_rgb, is_dark, false);
        let Some(_clip) = canvas.push_rounded_clip(rect, radius) else { return };

        // Sculpted frosted-white Tahoe half-face (`dock_05m55s.png`, `dock_06m05s.png`)
        let face_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 0.94 } },
            D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.86, g: 0.93, b: 1.0, a: 0.78 } },
        ];
        if let Ok(fb) = canvas.vertical_gradient(rect.top, rect.bottom, &face_stops) {
            unsafe {
                if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
                    if let Ok(sink) = path.Open() {
                        sink.BeginFigure(D2D_POINT_2F { x: px(0.56), y: py(0.08) }, D2D1_FIGURE_BEGIN_FILLED);
                        sink.AddLine(D2D_POINT_2F { x: px(0.84), y: py(0.08) });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: D2D_POINT_2F { x: px(0.92), y: py(0.08) },
                            point2: D2D_POINT_2F { x: px(0.92), y: py(0.16) },
                            point3: D2D_POINT_2F { x: px(0.92), y: py(0.24) },
                        });
                        sink.AddLine(D2D_POINT_2F { x: px(0.92), y: py(0.80) });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: D2D_POINT_2F { x: px(0.92), y: py(0.91) },
                            point2: D2D_POINT_2F { x: px(0.84), y: py(0.92) },
                            point3: D2D_POINT_2F { x: px(0.76), y: py(0.92) },
                        });
                        sink.AddLine(D2D_POINT_2F { x: px(0.52), y: py(0.92) });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: D2D_POINT_2F { x: px(0.49), y: py(0.74) },
                            point2: D2D_POINT_2F { x: px(0.51), y: py(0.62) },
                            point3: D2D_POINT_2F { x: px(0.54), y: py(0.58) },
                        });
                        sink.AddLine(D2D_POINT_2F { x: px(0.42), y: py(0.56) });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: D2D_POINT_2F { x: px(0.43), y: py(0.36) },
                            point2: D2D_POINT_2F { x: px(0.48), y: py(0.18) },
                            point3: D2D_POINT_2F { x: px(0.56), y: py(0.08) },
                        });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                        canvas.rt.FillGeometry(&path, &fb, None);
                    }
                }
            }
        }

        let style_st = round_stroke(canvas);
        if let (Ok(white_ink), Ok(dark_ink)) = (
            canvas.solid_brush(1.0, 1.0, 1.0, 0.94),
            canvas.solid_brush(0.14, 0.24, 0.42, 0.78),
        ) {
            let eye_w = (w * 0.056).max(1.7);
            let eye_h = (h * 0.125).max(3.2);
            unsafe {
                // Left eye frosted white, right eye recessed crystal dark
                for (ex_f, br) in [(0.30_f32, &white_ink), (0.71_f32, &dark_ink)] {
                    let ex = px(ex_f);
                    let ey = py(0.38);
                    canvas.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: ex - eye_w * 0.5, top: ey - eye_h * 0.5, right: ex + eye_w * 0.5, bottom: ey + eye_h * 0.5 },
                            radiusX: eye_w * 0.5,
                            radiusY: eye_w * 0.5,
                        },
                        br,
                    );
                }
                if let Ok(smile) = canvas.d2d_factory.CreatePathGeometry() {
                    if let Ok(sink) = smile.Open() {
                        sink.BeginFigure(D2D_POINT_2F { x: px(0.22), y: py(0.67) }, D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: D2D_POINT_2F { x: px(0.38), y: py(0.84) },
                            point2: D2D_POINT_2F { x: px(0.62), y: py(0.84) },
                            point3: D2D_POINT_2F { x: px(0.78), y: py(0.67) },
                        });
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                        canvas.rt.DrawGeometry(&smile, &white_ink, (w * 0.062).max(1.7 * dpi), style_st.as_ref());
                    }
                }
            }
        }
        canvas.pop_clip();
        return;
    }

    // Default (`frame_21m05s.png` Beta 2+ Tahoe) and Dark (`dock_05m35s.png`)
    let Some(_clip) = canvas.push_rounded_clip(rect, radius) else { return };

    if style == ICON_STYLE_DARK {
        let dark_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 0.16, g: 0.17, b: 0.20, a: 1.0 } },
            D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.06, g: 0.07, b: 0.09, a: 1.0 } },
        ];
        if let Ok(bg) = canvas.vertical_gradient(rect.top, rect.bottom, &dark_stops) {
            unsafe { canvas.rt.FillRectangle(&rect, &bg); }
        }
        let blue_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 0.24, g: 0.78, b: 1.0, a: 1.0 } },
            D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.06, g: 0.44, b: 0.96, a: 1.0 } },
        ];
        if let Ok(bb) = canvas.vertical_gradient(rect.top, rect.bottom, &blue_stops) {
            unsafe {
                if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
                    if let Ok(sink) = path.Open() {
                        sink.BeginFigure(D2D_POINT_2F { x: px(0.55), y: py(0.08) }, D2D1_FIGURE_BEGIN_FILLED);
                        sink.AddLine(D2D_POINT_2F { x: px(0.88), y: py(0.08) });
                        sink.AddLine(D2D_POINT_2F { x: px(0.92), y: py(0.20) });
                        sink.AddLine(D2D_POINT_2F { x: px(0.92), y: py(0.84) });
                        sink.AddLine(D2D_POINT_2F { x: px(0.82), y: py(0.92) });
                        sink.AddLine(D2D_POINT_2F { x: px(0.51), y: py(0.92) });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: D2D_POINT_2F { x: px(0.49), y: py(0.75) },
                            point2: D2D_POINT_2F { x: px(0.51), y: py(0.62) },
                            point3: D2D_POINT_2F { x: px(0.55), y: py(0.58) },
                        });
                        sink.AddLine(D2D_POINT_2F { x: px(0.43), y: py(0.56) });
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: D2D_POINT_2F { x: px(0.44), y: py(0.36) },
                            point2: D2D_POINT_2F { x: px(0.49), y: py(0.18) },
                            point3: D2D_POINT_2F { x: px(0.55), y: py(0.08) },
                        });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                        canvas.rt.FillGeometry(&path, &bb, None);
                    }
                }
            }
        }
        let style_st = round_stroke(canvas);
        if let (Ok(blue_ink), Ok(dark_ink)) = (
            canvas.solid_brush(0.22, 0.72, 1.0, 0.96),
            canvas.solid_brush(0.05, 0.08, 0.14, 0.92),
        ) {
            let eye_w = (w * 0.058).max(1.8);
            let eye_h = (h * 0.125).max(3.2);
            unsafe {
                for (ex_f, br) in [(0.30_f32, &blue_ink), (0.71_f32, &dark_ink)] {
                    let ex = px(ex_f);
                    let ey = py(0.38);
                    canvas.rt.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: ex - eye_w * 0.5, top: ey - eye_h * 0.5, right: ex + eye_w * 0.5, bottom: ey + eye_h * 0.5 },
                            radiusX: eye_w * 0.5,
                            radiusY: eye_w * 0.5,
                        },
                        br,
                    );
                }
                if let Ok(smile) = canvas.d2d_factory.CreatePathGeometry() {
                    if let Ok(sink) = smile.Open() {
                        sink.BeginFigure(D2D_POINT_2F { x: px(0.23), y: py(0.67) }, D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: D2D_POINT_2F { x: px(0.38), y: py(0.84) },
                            point2: D2D_POINT_2F { x: px(0.62), y: py(0.84) },
                            point3: D2D_POINT_2F { x: px(0.77), y: py(0.67) },
                        });
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                        canvas.rt.DrawGeometry(&smile, &blue_ink, (w * 0.064).max(1.7 * dpi), style_st.as_ref());
                    }
                }
            }
        }
        canvas.pop_clip();
        if let Ok(rim) = canvas.solid_brush(1.0, 1.0, 1.0, 0.32) {
            unsafe { canvas.rt.DrawRoundedRectangle(&rr, &rim, 1.0, None); }
        }
        return;
    }

    // Default macOS 26 Tahoe Finder: crisp pearl-white outer squircle + sculpted luminous Tahoe blue left face + subtle inner depth
    let white_stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 0.99, g: 0.995, b: 1.0, a: 1.0 } },
        D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.88, g: 0.92, b: 0.97, a: 1.0 } },
    ];
    if let Ok(wb) = canvas.vertical_gradient(rect.top, rect.bottom, &white_stops) {
        unsafe { canvas.rt.FillRectangle(&rect, &wb); }
    }

    let blue_stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 0.28, g: 0.80, b: 1.0, a: 1.0 } },
        D2D1_GRADIENT_STOP { position: 0.55, color: D2D1_COLOR_F { r: 0.10, g: 0.58, b: 0.99, a: 1.0 } },
        D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.05, g: 0.42, b: 0.95, a: 1.0 } },
    ];
    if let Ok(bb) = canvas.vertical_gradient(rect.top, rect.bottom, &blue_stops) {
        unsafe {
            if let Ok(path) = canvas.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = path.Open() {
                    sink.BeginFigure(D2D_POINT_2F { x: px(0.0), y: py(0.0) }, D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddLine(D2D_POINT_2F { x: px(0.56), y: py(0.0) });
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: D2D_POINT_2F { x: px(0.49), y: py(0.18) },
                        point2: D2D_POINT_2F { x: px(0.44), y: py(0.36) },
                        point3: D2D_POINT_2F { x: px(0.44), y: py(0.56) },
                    });
                    sink.AddLine(D2D_POINT_2F { x: px(0.55), y: py(0.58) });
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: D2D_POINT_2F { x: px(0.51), y: py(0.62) },
                        point2: D2D_POINT_2F { x: px(0.47), y: py(0.76) },
                        point3: D2D_POINT_2F { x: px(0.50), y: py(1.0) },
                    });
                    sink.AddLine(D2D_POINT_2F { x: px(0.0), y: py(1.0) });
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    canvas.rt.FillGeometry(&path, &bb, None);
                }
            }
        }
    }

    // Subtle Tahoe glass nose shadow edge
    if let Ok(nsh) = canvas.solid_brush(0.04, 0.20, 0.52, 0.16) {
        unsafe {
            canvas.rt.DrawLine(D2D_POINT_2F { x: px(0.44), y: py(0.57) }, D2D_POINT_2F { x: px(0.56), y: py(0.59) }, &nsh, 1.5 * dpi, None);
        }
    }

    let style_st = round_stroke(canvas);
    if let Ok(ink) = canvas.solid_brush(0.09, 0.13, 0.21, 0.90) {
        let eye_w = (w * 0.060).max(1.8);
        let eye_h = (h * 0.128).max(3.4);
        unsafe {
            for ex_f in [0.29_f32, 0.71_f32] {
                let ex = px(ex_f);
                let ey = py(0.37);
                canvas.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F { left: ex - eye_w * 0.5, top: ey - eye_h * 0.5, right: ex + eye_w * 0.5, bottom: ey + eye_h * 0.5 },
                        radiusX: eye_w * 0.5,
                        radiusY: eye_w * 0.5,
                    },
                    &ink,
                );
            }
            if let Ok(smile) = canvas.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = smile.Open() {
                    sink.BeginFigure(D2D_POINT_2F { x: px(0.23), y: py(0.67) }, D2D1_FIGURE_BEGIN_HOLLOW);
                    sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                        point1: D2D_POINT_2F { x: px(0.38), y: py(0.84) },
                        point2: D2D_POINT_2F { x: px(0.62), y: py(0.84) },
                        point3: D2D_POINT_2F { x: px(0.77), y: py(0.67) },
                    });
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    canvas.rt.DrawGeometry(&smile, &ink, (w * 0.064).max(1.7 * dpi), style_st.as_ref());
                }
            }
        }
    }

    canvas.pop_clip();

    // Crisp Tahoe 26 Liquid Glass edge catchlight
    if let Ok(rim) = canvas.solid_brush(1.0, 1.0, 1.0, 0.62) {
        unsafe { canvas.rt.DrawRoundedRectangle(&rr, &rim, 1.0, None); }
    }
}

/// Draws the macOS 26 Tahoe frameless obsidian Terminal squircle (default wrapper).
pub fn draw_terminal_squircle(canvas: &GlassCanvas, rect: D2D_RECT_F, radius: f32, dpi: f32) {
    draw_terminal_squircle_styled(canvas, rect, radius, dpi, ICON_STYLE_DEFAULT, (0, 122, 255), false);
}

/// Draws the authentic macOS 26 Tahoe frameless obsidian Terminal squircle (`frame_16m05s.png`)
/// across Default, Dark, Clear, and Tinted icon styles.
#[allow(clippy::too_many_arguments)]
pub fn draw_terminal_squircle_styled(
    canvas: &GlassCanvas,
    rect: D2D_RECT_F,
    radius: f32,
    dpi: f32,
    style: u32,
    accent_rgb: (u8, u8, u8),
    is_dark: bool,
) {
    let w = rect.right - rect.left;
    let rr = D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius };

    if style == ICON_STYLE_CLEAR || style == ICON_STYLE_TINTED {
        draw_tahoe_icon_squircle_base(canvas, rect, radius, style, accent_rgb, is_dark, false);
    } else {
        // Pure sleek obsidian gradient squircle (`frame_16m05s.png` — NO chunky grey bezel!)
        let scr_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 0.19, g: 0.21, b: 0.25, a: 1.0 } },
            D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.07, g: 0.08, b: 0.10, a: 1.0 } },
        ];
        if let Ok(scr) = canvas.vertical_gradient(rect.top, rect.bottom, &scr_stops) {
            unsafe { canvas.rt.FillRoundedRectangle(&rr, &scr); }
        }
        if let Ok(rim) = canvas.solid_brush(1.0, 1.0, 1.0, 0.34) {
            unsafe { canvas.rt.DrawRoundedRectangle(&rr, &rim, 1.0, None); }
        }
    }

    let st_stroke = round_stroke(canvas);
    if let Ok(white) = canvas.solid_brush(0.96, 0.98, 1.0, 0.96) {
        let stroke = (w * 0.072).max(1.8 * dpi);
        let cx = rect.left + w * 0.27;
        let cy = rect.top + w * 0.34;
        let d = w * 0.13;
        unsafe {
            canvas.rt.DrawLine(D2D_POINT_2F { x: cx - d * 0.55, y: cy - d * 0.62 }, D2D_POINT_2F { x: cx + d * 0.52, y: cy }, &white, stroke, st_stroke.as_ref());
            canvas.rt.DrawLine(D2D_POINT_2F { x: cx - d * 0.55, y: cy + d * 0.62 }, D2D_POINT_2F { x: cx + d * 0.52, y: cy }, &white, stroke, st_stroke.as_ref());
            canvas.rt.DrawLine(
                D2D_POINT_2F { x: cx + d * 0.95, y: cy + d * 0.72 },
                D2D_POINT_2F { x: cx + d * 2.35, y: cy + d * 0.72 },
                &white,
                stroke,
                st_stroke.as_ref(),
            );
        }
    }
}

/// Draws the macOS 26 Tahoe System Settings gear squircle (default wrapper).
pub fn draw_settings_squircle(canvas: &GlassCanvas, rect: D2D_RECT_F, radius: f32, dpi: f32) {
    draw_settings_squircle_styled(canvas, rect, radius, dpi, ICON_STYLE_DEFAULT, (0, 122, 255), false);
}

/// Draws the authentic macOS 26 Tahoe precision metallic System Settings squircle
/// (`dock_06m45s.png` Default, `dock_05m35s.png` Dark, `dock_05m55s.png` Clear, `dock_06m05s.png` Tinted).
#[allow(clippy::too_many_arguments)]
pub fn draw_settings_squircle_styled(
    canvas: &GlassCanvas,
    rect: D2D_RECT_F,
    radius: f32,
    dpi: f32,
    style: u32,
    accent_rgb: (u8, u8, u8),
    is_dark: bool,
) {
    let rr = D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius };
    let w = rect.right - rect.left;
    let cx = (rect.left + rect.right) * 0.5;
    let cy = (rect.top + rect.bottom) * 0.5;

    if style != ICON_STYLE_DEFAULT {
        draw_tahoe_icon_squircle_base(canvas, rect, radius, style, accent_rgb, is_dark, false);
    } else {
        // Sleek brushed metallic gunmetal-silver plate (`dock_06m45s.png`)
        let plate_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 0.68, g: 0.70, b: 0.74, a: 1.0 } },
            D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.41, g: 0.44, b: 0.49, a: 1.0 } },
        ];
        if let Ok(bg) = canvas.vertical_gradient(rect.top, rect.bottom, &plate_stops) {
            unsafe { canvas.rt.FillRoundedRectangle(&rr, &bg); }
        }
        if let Ok(rim) = canvas.solid_brush(1.0, 1.0, 1.0, 0.58) {
            unsafe { canvas.rt.DrawRoundedRectangle(&rr, &rim, 1.0, None); }
        }
    }

    if let (Ok(ring_b), Ok(inner_b)) = (
        canvas.solid_brush(0.95, 0.97, 1.0, if style == ICON_STYLE_CLEAR { 0.88 } else { 0.96 }),
        canvas.solid_brush(0.24, 0.27, 0.32, if style == ICON_STYLE_DEFAULT { 0.72 } else { 0.40 }),
    ) {
        let outer_r = w * 0.34;
        let mid_r = w * 0.26;
        let hub_r = w * 0.11;
        let st_stroke = round_stroke(canvas);
        unsafe {
            // 18 precision Tahoe fine gear teeth (`dock_06m45s.png`)
            let tooth_w = (w * 0.044).max(1.3 * dpi);
            for i in 0..18 {
                let ang = (i as f32) * std::f32::consts::TAU / 18.0;
                let p0 = D2D_POINT_2F { x: cx + (outer_r - w * 0.03) * ang.cos(), y: cy + (outer_r - w * 0.03) * ang.sin() };
                let p1 = D2D_POINT_2F { x: cx + (outer_r + w * 0.055) * ang.cos(), y: cy + (outer_r + w * 0.055) * ang.sin() };
                canvas.rt.DrawLine(p0, p1, &ring_b, tooth_w, st_stroke.as_ref());
            }
            // Outer metallic ring
            canvas.rt.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: outer_r, radiusY: outer_r }, &ring_b, (w * 0.068).max(1.8 * dpi), None);
            // Inner recessed track
            canvas.rt.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: mid_r, radiusY: mid_r }, &inner_b, (w * 0.045).max(1.2 * dpi), None);
            // 3 precision spokes
            for i in 0..3 {
                let ang = (i as f32) * std::f32::consts::TAU / 3.0 - std::f32::consts::FRAC_PI_2;
                let p1 = D2D_POINT_2F { x: cx + outer_r * 0.92 * ang.cos(), y: cy + outer_r * 0.92 * ang.sin() };
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: cy }, p1, &ring_b, (w * 0.058).max(1.6 * dpi), None);
            }
            // Center hub ring
            canvas.rt.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: hub_r, radiusY: hub_r }, &ring_b, (w * 0.052).max(1.5 * dpi), None);
        }
    }
}

/// Draws the new macOS 26 Tahoe **Apps** squircle (`full_00m05s.png`) — default wrapper.
pub fn draw_launchpad_squircle(canvas: &GlassCanvas, rect: D2D_RECT_F, radius: f32) {
    draw_apps_squircle_styled(canvas, rect, radius, 1.0, ICON_STYLE_DEFAULT, (0, 122, 255), false);
}

/// Draws the exact macOS 26 Tahoe **Apps** icon observed in `full_00m05s.png`, `dock_05m35s.png`,
/// `dock_05m55s.png`, and `dock_06m05s.png`:
/// top rounded Search bar capsule with tiny magnifying glass + 2×3 colorful mini app tiles!
#[allow(clippy::too_many_arguments)]
pub fn draw_apps_squircle_styled(
    canvas: &GlassCanvas,
    rect: D2D_RECT_F,
    radius: f32,
    dpi: f32,
    style: u32,
    accent_rgb: (u8, u8, u8),
    is_dark: bool,
) {
    let rr = D2D1_ROUNDED_RECT { rect, radiusX: radius, radiusY: radius };
    let w = rect.right - rect.left;
    let h = rect.bottom - rect.top;

    if style != ICON_STYLE_DEFAULT {
        draw_tahoe_icon_squircle_base(canvas, rect, radius, style, accent_rgb, is_dark, false);
    } else {
        // Pure pearl-white Tahoe Apps squircle (`full_00m05s.png`)
        let plate_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 } },
            D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.91, g: 0.93, b: 0.96, a: 1.0 } },
        ];
        if let Ok(bg) = canvas.vertical_gradient(rect.top, rect.bottom, &plate_stops) {
            unsafe { canvas.rt.FillRoundedRectangle(&rr, &bg); }
        }
        if let Ok(rim) = canvas.solid_brush(1.0, 1.0, 1.0, 0.80) {
            unsafe { canvas.rt.DrawRoundedRectangle(&rr, &rim, 1.0, None); }
        }
    }

    // 1. Top rounded Search bar capsule (`full_00m05s.png`)
    let pad_x = w * 0.165;
    let bar_h = h * 0.165;
    let bar_rc = D2D_RECT_F {
        left: rect.left + pad_x,
        top: rect.top + h * 0.165,
        right: rect.right - pad_x,
        bottom: rect.top + h * 0.165 + bar_h,
    };
    let bar_col = match style {
        ICON_STYLE_DARK => (0.32, 0.34, 0.38, 0.92),
        ICON_STYLE_CLEAR | ICON_STYLE_TINTED => (1.0, 1.0, 1.0, 0.34),
        _ => (0.64, 0.66, 0.70, 0.88),
    };
    if let (Ok(bar_b), Ok(mg_b)) = (
        canvas.solid_brush(bar_col.0, bar_col.1, bar_col.2, bar_col.3),
        canvas.solid_brush(1.0, 1.0, 1.0, 0.92),
    ) {
        unsafe {
            canvas.rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: bar_rc, radiusX: bar_h * 0.5, radiusY: bar_h * 0.5 },
                &bar_b,
            );
        }
        draw_magnifying_glass(
            canvas,
            bar_rc.left + bar_h * 0.58,
            (bar_rc.top + bar_rc.bottom) * 0.5,
            bar_h * 0.72,
            &mg_b,
            (w * 0.025).max(1.0 * dpi),
        );
    }

    // 2. 2 rows × 3 columns (6 rounded mini squircles!) matching `full_00m05s.png`
    let colors_default: [(f32, f32, f32); 6] = [
        (1.00, 0.56, 0.18), // Row 1 Col 1: Warm Tahoe Orange
        (1.00, 0.24, 0.54), // Row 1 Col 2: Vibrant Pink
        (0.18, 0.90, 0.71), // Row 1 Col 3: Mint Cyan
        (0.77, 0.56, 1.00), // Row 2 Col 1: Soft Lavender
        (0.36, 0.78, 1.00), // Row 2 Col 2: Sky Blue
        (0.77, 0.79, 0.82), // Row 2 Col 3: Warm Silver
    ];
    let tile_gap = w * 0.068;
    let tile_w = (w - pad_x * 2.0 - tile_gap * 2.0) / 3.0;
    let start_y = bar_rc.bottom + h * 0.11;
    let cr = (tile_w * 0.28).max(1.8);

    for (idx, (r, g, b)) in colors_default.iter().enumerate() {
        let row = idx / 3;
        let col = idx % 3;
        let x0 = rect.left + pad_x + col as f32 * (tile_w + tile_gap);
        let y0 = start_y + row as f32 * (tile_w + tile_gap);
        let tile_br = match style {
            ICON_STYLE_CLEAR | ICON_STYLE_TINTED => {
                // Frosted crystalline mini tiles (with top-right & bottom-right brighter like `dock_05m55s.png`!)
                let alpha = match idx {
                    2 => 0.86,
                    4 => 0.58,
                    5 => 0.36,
                    _ => 0.46,
                };
                canvas.solid_brush(1.0, 1.0, 1.0, alpha)
            }
            _ => canvas.solid_brush(*r, *g, *b, 0.98),
        };
        if let Ok(br) = tile_br {
            unsafe {
                canvas.rt.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F { left: x0, top: y0, right: x0 + tile_w, bottom: y0 + tile_w },
                        radiusX: cr,
                        radiusY: cr,
                    },
                    &br,
                );
            }
        }
    }
}

/// Draws the macOS 26 Tahoe sky-blue Folder icon (default wrapper).
pub fn draw_macos_folder_icon(
    canvas: &GlassCanvas,
    rect: D2D_RECT_F,
    dpi: f32,
    is_downloads: bool,
) {
    draw_macos_folder_icon_styled(canvas, rect, dpi, is_downloads, ICON_STYLE_DEFAULT, (0, 122, 255), false);
}

/// Draws the authentic macOS 26 Tahoe Folder icon across Default, Dark, Clear, and Tinted styles.
#[allow(clippy::too_many_arguments)]
pub fn draw_macos_folder_icon_styled(
    canvas: &GlassCanvas,
    rect: D2D_RECT_F,
    dpi: f32,
    is_downloads: bool,
    style: u32,
    accent_rgb: (u8, u8, u8),
    is_dark: bool,
) {
    let w = rect.right - rect.left;
    let h = rect.bottom - rect.top;
    let back_top = rect.top + h * 0.12;
    let body_top = rect.top + h * 0.25;
    let bot = rect.bottom - h * 0.06;
    let rad = (w * 0.13).max(3.0);

    let ar = accent_rgb.0 as f32 / 255.0;
    let ag = accent_rgb.1 as f32 / 255.0;
    let ab = accent_rgb.2 as f32 / 255.0;

    let (back_c, front_top, front_bot, badge_c) = match style {
        ICON_STYLE_DARK => (
            (0.12, 0.42, 0.72, 0.96),
            (0.22, 0.62, 0.94, 0.96),
            (0.10, 0.40, 0.76, 0.98),
            (0.05, 0.24, 0.48, 0.72),
        ),
        ICON_STYLE_CLEAR => {
            if is_dark {
                ((0.18, 0.23, 0.30, 0.56), (0.34, 0.40, 0.48, 0.54), (0.14, 0.19, 0.26, 0.60), (1.0, 1.0, 1.0, 0.84))
            } else {
                ((0.76, 0.85, 0.95, 0.44), (0.94, 0.98, 1.0, 0.52), (0.78, 0.88, 0.98, 0.40), (1.0, 1.0, 1.0, 0.92))
            }
        }
        ICON_STYLE_TINTED => (
            (ar * 0.42, ag * 0.45, ab * 0.52, 0.78),
            (ar * 0.72 + 0.14, ag * 0.72 + 0.14, ab * 0.72 + 0.16, 0.84),
            (ar * 0.38, ag * 0.42, ab * 0.50, 0.88),
            (1.0, 1.0, 1.0, 0.86),
        ),
        _ => (
            (0.18, 0.62, 0.95, 0.98),
            (0.49, 0.85, 1.0, 1.0),
            (0.24, 0.68, 0.98, 1.0),
            (0.08, 0.44, 0.78, 0.60),
        ),
    };

    if let Ok(back_b) = canvas.solid_brush(back_c.0, back_c.1, back_c.2, back_c.3) {
        unsafe {
            canvas.rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: rect.left + w * 0.04, top: back_top, right: rect.left + w * 0.46, bottom: body_top + h * 0.18 },
                    radiusX: rad * 0.7,
                    radiusY: rad * 0.7,
                },
                &back_b,
            );
            canvas.rt.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: rect.left + w * 0.04, top: back_top + h * 0.08, right: rect.right - w * 0.04, bottom: bot },
                    radiusX: rad,
                    radiusY: rad,
                },
                &back_b,
            );
        }
    }

    let front_rc = D2D_RECT_F { left: rect.left + w * 0.03, top: body_top, right: rect.right - w * 0.03, bottom: bot };
    let flap_stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: front_top.0, g: front_top.1, b: front_top.2, a: front_top.3 } },
        D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: front_bot.0, g: front_bot.1, b: front_bot.2, a: front_bot.3 } },
    ];
    let front_rr = D2D1_ROUNDED_RECT { rect: front_rc, radiusX: rad, radiusY: rad };
    if let Ok(fg) = canvas.vertical_gradient(front_rc.top, front_rc.bottom, &flap_stops) {
        unsafe { canvas.rt.FillRoundedRectangle(&front_rr, &fg); }
    }
    if let Ok(hi) = canvas.solid_brush(1.0, 1.0, 1.0, 0.56) {
        unsafe {
            canvas.rt.DrawRoundedRectangle(&front_rr, &hi, 0.9, None);
        }
    }

    if is_downloads {
        let cx = (front_rc.left + front_rc.right) * 0.5;
        let cy = (front_rc.top + front_rc.bottom) * 0.52;
        let r = (w * 0.19).max(5.0);
        let st_stroke = round_stroke(canvas);
        if let Ok(emboss) = canvas.solid_brush(badge_c.0, badge_c.1, badge_c.2, badge_c.3) {
            unsafe {
                canvas.rt.DrawEllipse(&D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r }, &emboss, 1.5 * dpi, None);
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx, y: cy - r * 0.48 }, D2D_POINT_2F { x: cx, y: cy + r * 0.45 }, &emboss, 1.6 * dpi, st_stroke.as_ref());
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx - r * 0.36, y: cy + r * 0.10 }, D2D_POINT_2F { x: cx, y: cy + r * 0.48 }, &emboss, 1.6 * dpi, st_stroke.as_ref());
                canvas.rt.DrawLine(D2D_POINT_2F { x: cx + r * 0.36, y: cy + r * 0.10 }, D2D_POINT_2F { x: cx, y: cy + r * 0.48 }, &emboss, 1.6 * dpi, st_stroke.as_ref());
            }
        }
    }
}

/// Draws the macOS 26 Tahoe Trash bin (default wrapper).
pub fn draw_macos_trash_icon(
    canvas: &GlassCanvas,
    rect: D2D_RECT_F,
    dpi: f32,
    has_items: bool,
) {
    draw_macos_trash_icon_styled(canvas, rect, dpi, has_items, ICON_STYLE_DEFAULT, (0, 122, 255), false);
}

/// Draws the NEW macOS 26 Tahoe smooth frosted matte tapered cylindrical Trash bin
/// (`dock_06m45s.png` porcelain-white Default, `dock_05m35s.png` obsidian-graphite Dark,
/// plus Clear & Tinted crystal variants — NO legacy wire mesh grid!).
#[allow(clippy::too_many_arguments)]
pub fn draw_macos_trash_icon_styled(
    canvas: &GlassCanvas,
    rect: D2D_RECT_F,
    dpi: f32,
    has_items: bool,
    style: u32,
    accent_rgb: (u8, u8, u8),
    is_dark: bool,
) {
    let w = rect.right - rect.left;
    let h = rect.bottom - rect.top;
    let cx = (rect.left + rect.right) * 0.5;
    let top_y = rect.top + h * 0.18;
    let bot_y = rect.bottom - h * 0.08;
    let top_rx = w * 0.36;
    let bot_rx = w * 0.28;

    let ar = accent_rgb.0 as f32 / 255.0;
    let ag = accent_rgb.1 as f32 / 255.0;
    let ab = accent_rgb.2 as f32 / 255.0;

    // 1. Inside rim shadow well
    let well_c = match style {
        ICON_STYLE_DARK => (0.14, 0.16, 0.19, 0.94),
        ICON_STYLE_CLEAR => (0.48, 0.58, 0.72, 0.42),
        ICON_STYLE_TINTED => (ar * 0.28, ag * 0.32, ab * 0.42, 0.75),
        _ => (0.68, 0.72, 0.77, 0.92),
    };
    if let Ok(wb) = canvas.solid_brush(well_c.0, well_c.1, well_c.2, well_c.3) {
        unsafe {
            canvas.rt.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: top_y }, radiusX: top_rx, radiusY: h * 0.068 },
                &wb,
            );
        }
    }

    // 2. Colorful crumpled papers/docs peeking out when Recycle Bin is non-empty (`dock_06m45s.png`!)
    if has_items {
        let scraps: &[(f32, f32, f32, f32, (f32, f32, f32))] = &[
            (-0.15, 0.01, 0.13, 0.085, (0.95, 0.97, 1.0)),  // Crisp white crumpled paper
            (0.06, -0.02, 0.13, 0.09, (1.00, 0.82, 0.20)),  // Yellow note scrap
            (0.18, 0.02, 0.10, 0.075, (0.20, 0.74, 1.0)),   // Sky-blue scrap
            (-0.02, 0.03, 0.12, 0.08, (0.98, 0.42, 0.36)),  // Coral accent scrap
        ];
        for (dx, dy, rx, ry, (r, g, b)) in scraps {
            let col = if style == ICON_STYLE_CLEAR || style == ICON_STYLE_TINTED {
                (0.95, 0.98, 1.0, 0.78)
            } else {
                (*r, *g, *b, 0.96)
            };
            if let Ok(sb) = canvas.solid_brush(col.0, col.1, col.2, col.3) {
                unsafe {
                    canvas.rt.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: D2D_POINT_2F { x: cx + w * *dx, y: top_y + h * *dy },
                            radiusX: w * *rx,
                            radiusY: h * *ry,
                        },
                        &sb,
                    );
                }
            }
        }
    }

    // 3. Smooth matte cylindrical Tahoe 26 body (left-to-right cylindrical lighting — NO wire mesh!)
    let (c_left, c_mid, c_right) = match style {
        ICON_STYLE_DARK => (
            D2D1_COLOR_F { r: 0.32, g: 0.34, b: 0.38, a: 0.96 },
            D2D1_COLOR_F { r: 0.24, g: 0.26, b: 0.30, a: 0.96 },
            D2D1_COLOR_F { r: 0.16, g: 0.18, b: 0.21, a: 0.98 },
        ),
        ICON_STYLE_CLEAR => {
            if is_dark {
                (
                    D2D1_COLOR_F { r: 0.36, g: 0.42, b: 0.52, a: 0.54 },
                    D2D1_COLOR_F { r: 0.22, g: 0.27, b: 0.36, a: 0.48 },
                    D2D1_COLOR_F { r: 0.14, g: 0.18, b: 0.26, a: 0.58 },
                )
            } else {
                (
                    D2D1_COLOR_F { r: 0.98, g: 0.99, b: 1.0, a: 0.56 },
                    D2D1_COLOR_F { r: 0.86, g: 0.92, b: 0.98, a: 0.42 },
                    D2D1_COLOR_F { r: 0.78, g: 0.86, b: 0.96, a: 0.52 },
                )
            }
        }
        ICON_STYLE_TINTED => (
            D2D1_COLOR_F { r: ar * 0.62 + 0.18, g: ag * 0.62 + 0.18, b: ab * 0.68 + 0.20, a: 0.84 },
            D2D1_COLOR_F { r: ar * 0.44 + 0.08, g: ag * 0.48 + 0.08, b: ab * 0.56 + 0.10, a: 0.80 },
            D2D1_COLOR_F { r: ar * 0.30 + 0.04, g: ag * 0.34 + 0.04, b: ab * 0.44 + 0.06, a: 0.88 },
        ),
        _ => (
            // Exact `dock_06m45s.png` smooth frosted porcelain-white cylindrical shading!
            D2D1_COLOR_F { r: 0.96, g: 0.97, b: 0.99, a: 0.96 },
            D2D1_COLOR_F { r: 0.88, g: 0.90, b: 0.93, a: 0.95 },
            D2D1_COLOR_F { r: 0.78, g: 0.81, b: 0.85, a: 0.96 },
        ),
    };
    let cyl_stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: c_left },
        D2D1_GRADIENT_STOP { position: 0.45, color: c_mid },
        D2D1_GRADIENT_STOP { position: 1.0, color: c_right },
    ];

    unsafe {
        if let (Ok(path), Ok(grad)) = (
            canvas.d2d_factory.CreatePathGeometry(),
            canvas.linear_gradient(
                D2D_POINT_2F { x: cx - top_rx, y: top_y },
                D2D_POINT_2F { x: cx + top_rx, y: top_y },
                &cyl_stops,
            ),
        ) {
            if let Ok(sink) = path.Open() {
                sink.BeginFigure(D2D_POINT_2F { x: cx - top_rx, y: top_y }, D2D1_FIGURE_BEGIN_FILLED);
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: D2D_POINT_2F { x: cx + top_rx, y: top_y },
                    size: D2D_SIZE_F { width: top_rx, height: h * 0.068 },
                    rotationAngle: 0.0,
                    sweepDirection: windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
                sink.AddLine(D2D_POINT_2F { x: cx + bot_rx, y: bot_y });
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: D2D_POINT_2F { x: cx - bot_rx, y: bot_y },
                    size: D2D_SIZE_F { width: bot_rx, height: h * 0.075 },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
                canvas.rt.FillGeometry(&path, &grad, None);

                // Crisp specular glass outline around the sleek matte bin
                if let Ok(edge) = canvas.solid_brush(1.0, 1.0, 1.0, if style == ICON_STYLE_DARK { 0.24 } else { 0.62 }) {
                    canvas.rt.DrawGeometry(&path, &edge, 0.95 * dpi, None);
                }
            }
        }

        // Bright crystalline front top rim lip (`dock_06m45s.png`)
        if let Ok(rim_stroke) = canvas.solid_brush(1.0, 1.0, 1.0, if style == ICON_STYLE_DARK { 0.34 } else { 0.88 }) {
            let rim = D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: cx, y: top_y },
                radiusX: top_rx,
                radiusY: h * 0.068,
            };
            canvas.rt.DrawEllipse(&rim, &rim_stroke, 1.15 * dpi, None);
        }
    }
}

/// Extracts a high-resolution (`48×48` or `64×64`) premultiplied BGRA Windows shell icon
/// for any file, folder, `.lnk` shortcut, or executable path using `SHGetImageList(SHIL_EXTRALARGE)`.
pub fn extract_shell_icon_bgra(path: &str, size: u32) -> Option<Vec<u8>> {
    if path.is_empty() {
        return None;
    }
    let mut wide: Vec<u16> = path.encode_utf16().collect();
    wide.push(0);
    unsafe {
        let mut sfi = SHFILEINFOW::default();
        let flags = if std::path::Path::new(path).exists() {
            SHGFI_SYSICONINDEX
        } else {
            SHGFI_SYSICONINDEX | SHGFI_USEFILEATTRIBUTES
        };
        let ok = SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut sfi),
            size_of::<SHFILEINFOW>() as u32,
            flags,
        );
        if ok != 0 {
            if let Ok(ilist) = SHGetImageList::<IImageList>(SHIL_EXTRALARGE as i32) {
                if let Ok(hicon) = ilist.GetIcon(sfi.iIcon, ILD_TRANSPARENT.0) {
                    if !hicon.is_invalid() {
                        let px = extract_hicon_bgra(hicon, size);
                        let _ = DestroyIcon(hicon);
                        if px.is_some() {
                            return px;
                        }
                    }
                }
            }
        }

        // Fallback to standard SHGFI_LARGEICON
        let mut sfi2 = SHFILEINFOW::default();
        let ok2 = SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut sfi2),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if ok2 != 0 && !sfi2.hIcon.is_invalid() {
            let px = extract_hicon_bgra(sfi2.hIcon, size);
            let _ = DestroyIcon(sfi2.hIcon);
            return px;
        }
    }
    None
}

#[allow(dead_code)]
fn _keep_brush_trait(_: &ID2D1Brush) {}
