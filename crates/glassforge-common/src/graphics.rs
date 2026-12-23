use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT,
    D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap, ID2D1DCRenderTarget, ID2D1Factory, ID2D1Layer,
    ID2D1LinearGradientBrush, ID2D1SolidColorBrush, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_PROPERTIES, D2D1_DRAW_TEXT_OPTIONS_CLIP,
    D2D1_EXTEND_MODE_CLAMP, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT,
    D2D1_GAMMA_2_2, D2D1_LAYER_OPTIONS_NONE, D2D1_LAYER_PARAMETERS,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT,
    DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT, DWRITE_TEXT_ALIGNMENT,
    DWRITE_WORD_WRAPPING_NO_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, GetDIBits,
    ReleaseDC, SelectObject, SetStretchBltMode, StretchBlt, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HALFTONE, HBITMAP, HDC, HGDIOBJ,
    SRCCOPY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DrawIconEx, GetIconInfo, UpdateLayeredWindow, DI_NORMAL, HICON, ICONINFO, ULW_ALPHA,
};
use windows::Foundation::Numerics::Matrix3x2;

use crate::GlassConfig;

/// Reusable Direct2D + DirectWrite 32-bit premultiplied ARGB offscreen canvas.
/// Supports both `BitBlt` onto DWM-extended windows and direct per-pixel alpha
/// `UpdateLayeredWindow` presentation for silky anti-aliased macOS Tahoe 26 Liquid Glass overlays.
pub struct GlassCanvas {
    pub d2d_factory: ID2D1Factory,
    pub dwrite_factory: IDWriteFactory,
    pub rt: ID2D1DCRenderTarget,
    mem_dc: HDC,
    dib: HBITMAP,
    old_obj: HGDIOBJ,
    bits: *mut u8,
    width: i32,
    height: i32,
}

impl GlassCanvas {
    pub fn new() -> windows::core::Result<Self> {
        unsafe {
            let d2d_factory: ID2D1Factory =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dwrite_factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;

            let rt_props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
            };
            let rt = d2d_factory.CreateDCRenderTarget(&rt_props)?;
            let mem_dc = CreateCompatibleDC(HDC::default());

            Ok(Self {
                d2d_factory,
                dwrite_factory,
                rt,
                mem_dc,
                dib: HBITMAP::default(),
                old_obj: HGDIOBJ::default(),
                bits: ptr::null_mut(),
                width: 0,
                height: 0,
            })
        }
    }

    pub fn ensure_size(&mut self, width: i32, height: i32) -> bool {
        let w = width.max(1);
        let h = height.max(1);
        if self.width == w && self.height == h && !self.dib.is_invalid() {
            return true;
        }
        unsafe {
            if !self.dib.is_invalid() {
                let _ = SelectObject(self.mem_dc, self.old_obj);
                let _ = DeleteObject(self.dib);
                self.dib = HBITMAP::default();
                self.bits = ptr::null_mut();
            }

            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // top-down 32bpp BGRA
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };

            let mut bits: *mut c_void = ptr::null_mut();
            let Ok(dib) = CreateDIBSection(self.mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
            else {
                return false;
            };
            self.old_obj = SelectObject(self.mem_dc, dib);
            self.dib = dib;
            self.bits = bits.cast();
            self.width = w;
            self.height = h;
            true
        }
    }

    pub fn begin_draw(&mut self, width: i32, height: i32) -> bool {
        if !self.ensure_size(width, height) {
            return false;
        }
        unsafe {
            if !self.bits.is_null() {
                ptr::write_bytes(self.bits, 0, (self.width * self.height * 4) as usize);
            }
            let rect = RECT {
                left: 0,
                top: 0,
                right: self.width,
                bottom: self.height,
            };
            if self.rt.BindDC(self.mem_dc, &rect).is_err() {
                return false;
            }
            self.rt.BeginDraw();
            self.rt.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }));
            true
        }
    }

    pub fn end_draw_to_hdc(&self, target_hdc: HDC) {
        unsafe {
            let _ = self.rt.EndDraw(None, None);
            let _ = BitBlt(
                target_hdc,
                0,
                0,
                self.width,
                self.height,
                self.mem_dc,
                0,
                0,
                SRCCOPY,
            );
        }
    }

    /// Ends the Direct2D draw pass and presents the premultiplied BGRA surface directly
    /// onto a `WS_EX_LAYERED` window via `UpdateLayeredWindow` with smooth per-pixel alpha.
    pub fn end_draw_layered(&self, hwnd: HWND, screen_x: i32, screen_y: i32, master_alpha: u8) {
        unsafe {
            let _ = self.rt.EndDraw(None, None);
            let screen_dc = GetDC(HWND::default());
            if screen_dc.is_invalid() {
                return;
            }
            let dst_pt = POINT {
                x: screen_x,
                y: screen_y,
            };
            let src_pt = POINT { x: 0, y: 0 };
            let sz = SIZE {
                cx: self.width,
                cy: self.height,
            };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: master_alpha,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let _ = UpdateLayeredWindow(
                hwnd,
                screen_dc,
                Some(&dst_pt),
                Some(&sz),
                self.mem_dc,
                Some(&src_pt),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
            let _ = ReleaseDC(HWND::default(), screen_dc);
        }
    }

    pub fn solid_brush(
        &self,
        r: f32,
        g: f32,
        b: f32,
        a: f32,
    ) -> windows::core::Result<ID2D1SolidColorBrush> {
        unsafe {
            self.rt
                .CreateSolidColorBrush(&D2D1_COLOR_F { r, g, b, a }, None)
        }
    }

    pub fn vertical_gradient(
        &self,
        top_y: f32,
        bottom_y: f32,
        stops: &[D2D1_GRADIENT_STOP],
    ) -> windows::core::Result<ID2D1LinearGradientBrush> {
        self.linear_gradient(
            D2D_POINT_2F { x: 0.0, y: top_y },
            D2D_POINT_2F { x: 0.0, y: bottom_y },
            stops,
        )
    }

    pub fn linear_gradient(
        &self,
        start: D2D_POINT_2F,
        end: D2D_POINT_2F,
        stops: &[D2D1_GRADIENT_STOP],
    ) -> windows::core::Result<ID2D1LinearGradientBrush> {
        unsafe {
            let collection = self.rt.CreateGradientStopCollection(
                stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            )?;
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: start,
                endPoint: end,
            };
            self.rt.CreateLinearGradientBrush(&props, None, &collection)
        }
    }

    pub fn text_format(
        &self,
        family: PCWSTR,
        size: f32,
        weight: DWRITE_FONT_WEIGHT,
        align: DWRITE_TEXT_ALIGNMENT,
        valign: DWRITE_PARAGRAPH_ALIGNMENT,
    ) -> windows::core::Result<IDWriteTextFormat> {
        unsafe {
            let fmt = self.dwrite_factory.CreateTextFormat(
                family,
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!("en-us"),
            )?;
            let _ = fmt.SetTextAlignment(align);
            let _ = fmt.SetParagraphAlignment(valign);
            let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            Ok(fmt)
        }
    }

    pub fn draw_text(
        &self,
        text: &str,
        format: &IDWriteTextFormat,
        rect: D2D_RECT_F,
        brush: &ID2D1SolidColorBrush,
    ) {
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            self.rt.DrawText(
                &wide,
                format,
                &rect,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    /// Draws crisp text with a soft macOS Tahoe 26 legibility drop shadow (for transparent Menu Bar).
    pub fn draw_text_shadowed(
        &self,
        text: &str,
        format: &IDWriteTextFormat,
        rect: D2D_RECT_F,
        fg_brush: &ID2D1SolidColorBrush,
        shadow_alpha: f32,
        dpi: f32,
    ) {
        if shadow_alpha > 0.01 {
            if let Ok(shadow) = self.solid_brush(0.0, 0.0, 0.0, shadow_alpha) {
                let srect = D2D_RECT_F {
                    left: rect.left,
                    top: rect.top + 0.9 * dpi,
                    right: rect.right,
                    bottom: rect.bottom + 0.9 * dpi,
                };
                self.draw_text(text, format, srect, &shadow);
            }
        }
        self.draw_text(text, format, rect, fg_brush);
    }

    /// Pushes a geometric anti-aliased rounded-rectangle clip layer. Call `pop_clip` when done.
    pub fn push_rounded_clip(&self, rect: D2D_RECT_F, radius: f32) -> Option<ID2D1Layer> {
        unsafe {
            let rr = D2D1_ROUNDED_RECT {
                rect,
                radiusX: radius,
                radiusY: radius,
            };
            let geom = self.d2d_factory.CreateRoundedRectangleGeometry(&rr).ok()?;
            let layer = self.rt.CreateLayer(None).ok()?;
            let params = D2D1_LAYER_PARAMETERS {
                contentBounds: rect,
                geometricMask: std::mem::ManuallyDrop::new(Some(geom.into())),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: Matrix3x2::identity(),
                opacity: 1.0,
                opacityBrush: std::mem::ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS_NONE,
            };
            self.rt.PushLayer(&params, &layer);
            // Release the extra COM ref held by ManuallyDrop geometricMask after PushLayer copied it
            let _ = std::mem::ManuallyDrop::into_inner(params.geometricMask);
            Some(layer)
        }
    }

    pub fn pop_clip(&self) {
        unsafe {
            self.rt.PopLayer();
        }
    }

    /// Draws a soft multi-step ambient drop shadow beneath a rounded capsule/card.
    pub fn draw_soft_shadow(
        &self,
        rect: D2D_RECT_F,
        radius: f32,
        dpi: f32,
        intensity: f32,
    ) {
        let layers = [
            (7.5 * dpi, 4.5 * dpi, 0.045 * intensity),
            (4.2 * dpi, 2.8 * dpi, 0.075 * intensity),
            (1.8 * dpi, 1.4 * dpi, 0.11 * intensity),
        ];
        for (spread, dy, alpha) in layers {
            if let Ok(sh) = self.solid_brush(0.02, 0.04, 0.09, alpha.clamp(0.0, 0.35)) {
                let rr = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: rect.left - spread * 0.55,
                        top: rect.top - spread * 0.25 + dy,
                        right: rect.right + spread * 0.55,
                        bottom: rect.bottom + spread * 0.65 + dy,
                    },
                    radiusX: radius + spread * 0.45,
                    radiusY: radius + spread * 0.45,
                };
                unsafe {
                    self.rt.FillRoundedRectangle(&rr, &sh);
                }
            }
        }
    }

    /// Renders a genuine macOS Tahoe 26 Liquid Glass capsule/panel with optional live blurred
    /// desktop backdrop, soft ambient shadow, luminous tint plate, curved glass refraction sheen,
    /// and crisp directional specular rim bevel.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_tahoe_liquid_glass(
        &self,
        rect: D2D_RECT_F,
        radius: f32,
        config: &GlassConfig,
        backdrop: Option<(&ID2D1Bitmap, D2D_RECT_F)>,
        surface_alpha_boost: f32,
        draw_shadow: bool,
        dpi: f32,
    ) {
        if draw_shadow {
            self.draw_soft_shadow(rect, radius, dpi, 1.0);
        }

        // 1. Optional live blurred desktop backdrop refracted inside the exact capsule silhouette
        if let Some((bmp, full_canvas_rect)) = backdrop {
            if let Some(_layer) = self.push_rounded_clip(rect, radius) {
                unsafe {
                    self.rt.DrawBitmap(
                        bmp,
                        Some(&full_canvas_rect),
                        1.0,
                        D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                        None,
                    );
                }
                self.pop_clip();
            }
        }

        // 2. Base translucent Liquid Glass material + specular dome + directional rim
        self.draw_liquid_glass_panel(rect, radius, config, surface_alpha_boost);
    }

    /// Renders a multi-layer macOS Tahoe 26 Liquid Glass panel (translucent fill + curved specular
    /// top refraction sheen + bottom glass bounce + crisp luminous directional bevel rim).
    pub fn draw_liquid_glass_panel(
        &self,
        rect: D2D_RECT_F,
        radius: f32,
        config: &GlassConfig,
        surface_alpha_boost: f32,
    ) {
        let is_dark = config.effective_is_dark();
        let (pr, pg, pb) = config.effective_rgb();
        let rr = D2D1_ROUNDED_RECT {
            rect,
            radiusX: radius,
            radiusY: radius,
        };

        let eff_opacity = config.effective_opacity_percent();
        let contrast_mul = if config.reduce_transparency != 0 {
            1.48
        } else {
            1.0
        };
        let base_alpha = ((eff_opacity as f32 / 100.0) * 0.44 * surface_alpha_boost * contrast_mul)
            .clamp(0.08, 0.90);
        let blur_sheen = ((config.blur_sigma as f32 / 48.0) * 0.16).clamp(0.03, 0.22);
        let rim_scale = (config.specular_rim_pct as f32 / 64.0).clamp(0.18, 1.55);

        let r = pr as f32 / 255.0;
        let g = pg as f32 / 255.0;
        let b = pb as f32 / 255.0;

        // 1. Base translucent glass tint plate
        if let Ok(fill) = self.solid_brush(r, g, b, base_alpha) {
            unsafe {
                self.rt.FillRoundedRectangle(&rr, &fill);
            }
        }

        // 2. Curved macOS Tahoe 26 Liquid Glass specular refraction sheen + lower lens bounce
        let top_sheen = (if is_dark {
            0.18 + blur_sheen * 0.45
        } else {
            0.44 + blur_sheen * 0.65
        } * rim_scale)
            .clamp(0.03, 0.72);
        let mid_sheen = if is_dark { 0.02 } else { 0.06 };
        let bottom_bounce = (if is_dark { 0.11 } else { 0.22 } * rim_scale).clamp(0.02, 0.38);

        let stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: D2D1_COLOR_F {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                    a: top_sheen,
                },
            },
            D2D1_GRADIENT_STOP {
                position: 0.30,
                color: D2D1_COLOR_F {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                    a: mid_sheen,
                },
            },
            D2D1_GRADIENT_STOP {
                position: 0.78,
                color: D2D1_COLOR_F {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                    a: 0.0,
                },
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: D2D1_COLOR_F {
                    r: 0.94,
                    g: 0.98,
                    b: 1.0,
                    a: bottom_bounce,
                },
            },
        ];
        if let Ok(grad) = self.vertical_gradient(rect.top, rect.bottom, &stops) {
            unsafe {
                self.rt.FillRoundedRectangle(&rr, &grad);
            }
        }

        // 3. Subtle dark edge separation stroke for crisp definition over bright skies/waves
        if let Ok(outer_sep) = self.solid_brush(0.04, 0.08, 0.16, if is_dark { 0.28 } else { 0.13 })
        {
            let outer_rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: rect.left + 0.35,
                    top: rect.top + 0.35,
                    right: rect.right - 0.35,
                    bottom: rect.bottom - 0.35,
                },
                radiusX: (radius - 0.35).max(0.0),
                radiusY: (radius - 0.35).max(0.0),
            };
            unsafe {
                self.rt.DrawRoundedRectangle(&outer_rr, &outer_sep, 0.85, None);
            }
        }

        // 4. Signature macOS Tahoe 26 directional diagonal specular glass rim (top-left bright catchlight + bottom-right bounce)
        let rim_top_a = (if is_dark { 0.42 } else { 0.82 } * rim_scale).clamp(0.08, 0.94);
        let rim_mid_a = (if is_dark { 0.14 } else { 0.30 } * rim_scale).clamp(0.03, 0.48);
        let rim_bot_a = (if is_dark { 0.28 } else { 0.56 } * rim_scale).clamp(0.06, 0.72);
        let rim_stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: D2D1_COLOR_F {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                    a: rim_top_a,
                },
            },
            D2D1_GRADIENT_STOP {
                position: 0.48,
                color: D2D1_COLOR_F {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                    a: rim_mid_a,
                },
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: D2D1_COLOR_F {
                    r: 0.92,
                    g: 0.97,
                    b: 1.0,
                    a: rim_bot_a,
                },
            },
        ];
        let inset_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: rect.left + 1.0,
                top: rect.top + 1.0,
                right: rect.right - 1.0,
                bottom: rect.bottom - 1.0,
            },
            radiusX: (radius - 1.0).max(0.0),
            radiusY: (radius - 1.0).max(0.0),
        };
        if let Ok(rim_grad) = self.linear_gradient(
            D2D_POINT_2F {
                x: rect.left,
                y: rect.top,
            },
            D2D_POINT_2F {
                x: rect.right,
                y: rect.bottom,
            },
            &rim_stops,
        ) {
            unsafe {
                self.rt.DrawRoundedRectangle(&inset_rr, &rim_grad, 1.35, None);
            }
        }
    }

    /// Renders the signature macOS 26 Tahoe Liquid Glass Floating Dock pill (`full_00m05s.png`,
    /// `dock_05m05s.png`, `dock_05m55s.png`, `dock_06m35s.png`):
    /// ultra-clear translucent refraction plate, luminous top edge, crystal center,
    /// bright lower caustic refraction edge, 3-layer specular bevel rim, and optional
    /// interactive cursor specular sheen gliding along the glass surface.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_tahoe_dock_pill(
        &self,
        rect: D2D_RECT_F,
        radius: f32,
        config: &GlassConfig,
        cursor_axis: Option<f32>,
        vertical: bool,
        dpi: f32,
    ) {
        let is_dark = config.effective_is_dark();
        let (pr, pg, pb) = config.effective_rgb();
        let rr = D2D1_ROUNDED_RECT {
            rect,
            radiusX: radius,
            radiusY: radius,
        };
        let rim_scale = (config.specular_rim_pct as f32 / 68.0).clamp(0.25, 1.45);
        let eff_op = config.effective_opacity_percent() as f32 / 100.0;

        // 1. Multi-layer soft ambient elevation shadow beneath the floating Dock capsule
        let sh_layers = [
            (9.0 * dpi, 5.5 * dpi, 0.055),
            (5.0 * dpi, 3.2 * dpi, 0.095),
            (2.0 * dpi, 1.4 * dpi, 0.14),
        ];
        for (spread, dy, alpha) in sh_layers {
            if let Ok(sh) = self.solid_brush(0.01, 0.03, 0.08, alpha) {
                let srr = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: rect.left - spread * 0.45,
                        top: rect.top - spread * 0.15 + dy,
                        right: rect.right + spread * 0.45,
                        bottom: rect.bottom + spread * 0.55 + dy,
                    },
                    radiusX: radius + spread * 0.42,
                    radiusY: radius + spread * 0.42,
                };
                unsafe {
                    self.rt.FillRoundedRectangle(&srr, &sh);
                }
            }
        }

        // 2. Ultra-clear Liquid Glass base body (preserves live Acrylic wallpaper/window color beneath!)
        let base_a = if config.reduce_transparency != 0 {
            0.84
        } else if is_dark {
            (eff_op * 0.42).clamp(0.16, 0.52)
        } else {
            (eff_op * 0.30).clamp(0.11, 0.38)
        };
        if let Ok(fill) = self.solid_brush(
            pr as f32 / 255.0,
            pg as f32 / 255.0,
            pb as f32 / 255.0,
            base_a,
        ) {
            unsafe {
                self.rt.FillRoundedRectangle(&rr, &fill);
            }
        }

        // 3. Vertical optical glass refraction profile:
        // crisp soft top sky sheen -> ultra-clear middle lens -> bright lower caustic glass glow
        let top_a = (if is_dark { 0.14 } else { 0.28 } * rim_scale).clamp(0.04, 0.46);
        let mid_a = if is_dark { 0.02 } else { 0.05 };
        let bot_a = (if is_dark { 0.18 } else { 0.34 } * rim_scale).clamp(0.06, 0.52);
        let body_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: top_a } },
            D2D1_GRADIENT_STOP { position: 0.18, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: mid_a } },
            D2D1_GRADIENT_STOP { position: 0.78, color: D2D1_COLOR_F { r: 0.96, g: 0.99, b: 1.0, a: 0.01 } },
            D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.94, g: 0.98, b: 1.0, a: bot_a } },
        ];
        if let Ok(grad) = self.vertical_gradient(rect.top, rect.bottom, &body_stops) {
            unsafe {
                self.rt.FillRoundedRectangle(&rr, &grad);
            }
        }

        // 4. Interactive Tahoe 26 Liquid Glass cursor specular caustic highlight gliding under hover
        if let Some(mpos) = cursor_axis {
            let span = (88.0 * dpi).max(48.0);
            let glow_stops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 0.0 } },
                D2D1_GRADIENT_STOP { position: 0.5, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: if is_dark { 0.16 } else { 0.24 } * rim_scale } },
                D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 0.0 } },
            ];
            let (p0, p1) = if vertical {
                (D2D_POINT_2F { x: rect.left, y: mpos - span }, D2D_POINT_2F { x: rect.left, y: mpos + span })
            } else {
                (D2D_POINT_2F { x: mpos - span, y: rect.top }, D2D_POINT_2F { x: mpos + span, y: rect.top })
            };
            if let Ok(glow) = self.linear_gradient(p0, p1, &glow_stops) {
                unsafe {
                    self.rt.FillRoundedRectangle(&rr, &glow);
                }
            }
        }

        // 5. Outer razor-thin contrast edge (keeps pill crisp over bright white windows like `dock_05m05s.png`!)
        if let Ok(outer_sep) = self.solid_brush(0.03, 0.06, 0.14, if is_dark { 0.36 } else { 0.16 }) {
            let outer_rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: rect.left + 0.3,
                    top: rect.top + 0.3,
                    right: rect.right - 0.3,
                    bottom: rect.bottom - 0.3,
                },
                radiusX: (radius - 0.3).max(1.0),
                radiusY: (radius - 0.3).max(1.0),
            };
            unsafe {
                self.rt.DrawRoundedRectangle(&outer_rr, &outer_sep, 0.85, None);
            }
        }

        // 6. Primary Tahoe 26 Liquid Glass perimeter specular rim:
        // delicate upper highlight + BRIGHT luminous bottom refraction line sweeping around the endcaps!
        let rim_top = (if is_dark { 0.34 } else { 0.44 } * rim_scale).clamp(0.10, 0.72);
        let rim_mid = (if is_dark { 0.20 } else { 0.32 } * rim_scale).clamp(0.06, 0.56);
        let rim_bot = (if is_dark { 0.62 } else { 0.88 } * rim_scale).clamp(0.20, 0.96);
        let rim_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: rim_top } },
            D2D1_GRADIENT_STOP { position: 0.50, color: D2D1_COLOR_F { r: 0.95, g: 0.98, b: 1.0, a: rim_mid } },
            D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: rim_bot } },
        ];
        let rim_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: rect.left + 0.95,
                top: rect.top + 0.95,
                right: rect.right - 0.95,
                bottom: rect.bottom - 0.95,
            },
            radiusX: (radius - 0.95).max(1.0),
            radiusY: (radius - 0.95).max(1.0),
        };
        if let Ok(rim_grad) = self.vertical_gradient(rect.top, rect.bottom, &rim_stops) {
            unsafe {
                self.rt.DrawRoundedRectangle(&rim_rr, &rim_grad, 1.35 * dpi.min(1.35), None);
            }
        }

        // 7. Delicate inner diagonal catchlight bevel for physical 3D glass thickness
        let inner_stops = [
            D2D1_GRADIENT_STOP { position: 0.0, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: (0.48 * rim_scale).min(0.65) } },
            D2D1_GRADIENT_STOP { position: 0.45, color: D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 0.04 } },
            D2D1_GRADIENT_STOP { position: 1.0, color: D2D1_COLOR_F { r: 0.92, g: 0.97, b: 1.0, a: (0.34 * rim_scale).min(0.50) } },
        ];
        let inner_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: rect.left + 2.0,
                top: rect.top + 2.0,
                right: rect.right - 2.0,
                bottom: rect.bottom - 2.0,
            },
            radiusX: (radius - 2.0).max(1.0),
            radiusY: (radius - 2.0).max(1.0),
        };
        if let Ok(in_grad) = self.linear_gradient(
            D2D_POINT_2F { x: rect.left, y: rect.top },
            D2D_POINT_2F { x: rect.right, y: rect.bottom },
            &inner_stops,
        ) {
            unsafe {
                self.rt.DrawRoundedRectangle(&inner_rr, &in_grad, 0.8, None);
            }
        }
    }

    /// Creates a premultiplied BGRA Direct2D bitmap from a raw BGRA pixel buffer.
    pub fn create_bitmap_from_bgra(
        &self,
        width: u32,
        height: u32,
        bgra_premultiplied: &[u8],
    ) -> Option<ID2D1Bitmap> {
        if width == 0 || height == 0 || bgra_premultiplied.len() < (width * height * 4) as usize {
            return None;
        }
        let props = D2D1_BITMAP_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
        };
        unsafe {
            self.rt
                .CreateBitmap(
                    D2D_SIZE_U { width, height },
                    Some(bgra_premultiplied.as_ptr().cast()),
                    width * 4,
                    &props,
                )
                .ok()
        }
    }
}

impl Drop for GlassCanvas {
    fn drop(&mut self) {
        unsafe {
            if !self.dib.is_invalid() {
                let _ = SelectObject(self.mem_dc, self.old_obj);
                let _ = DeleteObject(self.dib);
            }
            if !self.mem_dc.is_invalid() {
                let _ = DeleteDC(self.mem_dc);
            }
        }
    }
}

/// Captures a screen region, downscales 2× for ultra-fast O(1)-per-pixel 3-pass Gaussian-approx
/// blur, lifts vibrancy slightly (macOS Liquid Glass saturation/luminance boost), and returns
/// an opaque premultiplied BGRA buffer `(bw, bh, bgra)` ready to clip behind floating capsules.
pub fn capture_blurred_desktop_bgra(
    screen_x: i32,
    screen_y: i32,
    width: i32,
    height: i32,
    blur_sigma: u32,
    vibrancy: f32,
) -> Option<(u32, u32, Vec<u8>)> {
    if width < 4 || height < 4 {
        return None;
    }
    let div = if width > 900 || height > 700 { 4 } else { 2 };
    let bw = ((width + div - 1) / div).max(4);
    let bh = ((height + div - 1) / div).max(4);

    unsafe {
        let screen_dc = GetDC(HWND::default());
        if screen_dc.is_invalid() {
            return None;
        }
        let mem_dc = CreateCompatibleDC(screen_dc);
        if mem_dc.is_invalid() {
            let _ = ReleaseDC(HWND::default(), screen_dc);
            return None;
        }
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: bw,
                biHeight: -bh,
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
            return None;
        };
        let old = SelectObject(mem_dc, dib);
        let _ = SetStretchBltMode(mem_dc, HALFTONE);
        let _ = StretchBlt(
            mem_dc, 0, 0, bw, bh, screen_dc, screen_x, screen_y, width, height, SRCCOPY,
        );

        let len = (bw * bh * 4) as usize;
        let mut buf = vec![0u8; len];
        if !bits.is_null() {
            ptr::copy_nonoverlapping(bits.cast::<u8>(), buf.as_mut_ptr(), len);
        }

        let _ = SelectObject(mem_dc, old);
        let _ = DeleteObject(dib);
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(HWND::default(), screen_dc);

        let rad = ((blur_sigma as i32) / 4).clamp(2, 14);
        let mut tmp = vec![0u8; len];
        for _ in 0..3 {
            box_blur_h(&buf, &mut tmp, bw as usize, bh as usize, rad as usize);
            box_blur_v(&tmp, &mut buf, bw as usize, bh as usize, rad as usize);
        }

        // Apply subtle macOS Liquid Glass optical vibrancy & set opaque alpha
        let vib = vibrancy.clamp(0.85, 1.35);
        for px in buf.chunks_exact_mut(4) {
            let b = px[0] as f32;
            let g = px[1] as f32;
            let r = px[2] as f32;
            let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let nr = (lum + (r - lum) * vib).clamp(0.0, 255.0) as u8;
            let ng = (lum + (g - lum) * vib).clamp(0.0, 255.0) as u8;
            let nb = (lum + (b - lum) * vib).clamp(0.0, 255.0) as u8;
            px[0] = nb;
            px[1] = ng;
            px[2] = nr;
            px[3] = 255;
        }

        Some((bw as u32, bh as u32, buf))
    }
}

fn box_blur_h(src: &[u8], dst: &mut [u8], w: usize, h: usize, r: usize) {
    let diam = (r * 2 + 1) as u32;
    let wm1 = w - 1;
    for y in 0..h {
        let row = y * w * 4;
        let mut sb = 0u32;
        let mut sg = 0u32;
        let mut sr = 0u32;
        // Initialize window centered at x = 0
        let p0 = row;
        sb += src[p0] as u32 * (r as u32 + 1);
        sg += src[p0 + 1] as u32 * (r as u32 + 1);
        sr += src[p0 + 2] as u32 * (r as u32 + 1);
        for i in 1..=r {
            let idx = row + i.min(wm1) * 4;
            sb += src[idx] as u32;
            sg += src[idx + 1] as u32;
            sr += src[idx + 2] as u32;
        }
        for x in 0..w {
            let out = row + x * 4;
            dst[out] = (sb / diam) as u8;
            dst[out + 1] = (sg / diam) as u8;
            dst[out + 2] = (sr / diam) as u8;
            dst[out + 3] = 255;

            let rem_x = x.saturating_sub(r);
            let add_x = (x + r + 1).min(wm1);
            let r_idx = row + rem_x * 4;
            let a_idx = row + add_x * 4;
            sb = sb + src[a_idx] as u32 - src[r_idx] as u32;
            sg = sg + src[a_idx + 1] as u32 - src[r_idx + 1] as u32;
            sr = sr + src[a_idx + 2] as u32 - src[r_idx + 2] as u32;
        }
    }
}

fn box_blur_v(src: &[u8], dst: &mut [u8], w: usize, h: usize, r: usize) {
    let diam = (r * 2 + 1) as u32;
    let hm1 = h - 1;
    let stride = w * 4;
    for x in 0..w {
        let col = x * 4;
        let mut sb = src[col] as u32 * (r as u32 + 1);
        let mut sg = src[col + 1] as u32 * (r as u32 + 1);
        let mut sr = src[col + 2] as u32 * (r as u32 + 1);
        for i in 1..=r {
            let idx = i.min(hm1) * stride + col;
            sb += src[idx] as u32;
            sg += src[idx + 1] as u32;
            sr += src[idx + 2] as u32;
        }
        for y in 0..h {
            let out = y * stride + col;
            dst[out] = (sb / diam) as u8;
            dst[out + 1] = (sg / diam) as u8;
            dst[out + 2] = (sr / diam) as u8;
            dst[out + 3] = 255;

            let rem_y = y.saturating_sub(r);
            let add_y = (y + r + 1).min(hm1);
            let r_idx = rem_y * stride + col;
            let a_idx = add_y * stride + col;
            sb = sb + src[a_idx] as u32 - src[r_idx] as u32;
            sg = sg + src[a_idx + 1] as u32 - src[r_idx + 1] as u32;
            sr = sr + src[a_idx + 2] as u32 - src[r_idx + 2] as u32;
        }
    }
}

/// Extracts a 32-bit premultiplied BGRA pixel buffer from any Win32 `HICON`.
/// Supports both modern alpha-channel 32-bit icons and legacy XOR/AND mask icons cleanly.
pub fn extract_hicon_bgra(hicon: HICON, size: u32) -> Option<Vec<u8>> {
    if hicon.is_invalid() || size == 0 {
        return None;
    }
    let sz = size as i32;
    unsafe {
        let mem_dc = CreateCompatibleDC(HDC::default());
        if mem_dc.is_invalid() {
            return None;
        }

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: sz,
                biHeight: -sz,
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
            return None;
        };

        let old = SelectObject(mem_dc, dib);
        let byte_len = (sz * sz * 4) as usize;
        ptr::write_bytes(bits.cast::<u8>(), 0, byte_len);

        let _ = DrawIconEx(mem_dc, 0, 0, hicon, sz, sz, 0, None, DI_NORMAL);

        let mut pixels = vec![0u8; byte_len];
        let _ = GetDIBits(
            mem_dc,
            dib,
            0,
            size,
            Some(pixels.as_mut_ptr().cast()),
            &mut bmi,
            DIB_RGB_COLORS,
        );

        let _ = SelectObject(mem_dc, old);
        let _ = DeleteObject(dib);
        let _ = DeleteDC(mem_dc);

        let has_alpha = pixels.chunks_exact(4).any(|px| px[3] != 0);
        if !has_alpha {
            let mut info = ICONINFO::default();
            if GetIconInfo(hicon, &mut info).is_ok() {
                if !info.hbmColor.is_invalid() {
                    let _ = DeleteObject(info.hbmColor);
                }
                if !info.hbmMask.is_invalid() {
                    let _ = DeleteObject(info.hbmMask);
                }
            }
            for px in pixels.chunks_exact_mut(4) {
                if px[0] != 0 || px[1] != 0 || px[2] != 0 {
                    px[3] = 255;
                }
            }
        } else {
            for px in pixels.chunks_exact_mut(4) {
                let a = px[3] as u32;
                px[0] = ((px[0] as u32 * a) / 255) as u8;
                px[1] = ((px[1] as u32 * a) / 255) as u8;
                px[2] = ((px[2] as u32 * a) / 255) as u8;
            }
        }

        if pixels.chunks_exact(4).all(|px| px[3] == 0) {
            return None;
        }

        Some(pixels)
    }
}

/// macOS Tahoe 26 **Dark** icon style: boosts chromatic vibrancy & lifts shadows so icons pop
/// crisply atop obsidian charcoal squircle plates.
pub fn convert_bgra_to_dark_icon(src: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(src.len());
    for px in src.chunks_exact(4) {
        let a = px[3] as f32 / 255.0;
        if a <= 0.001 {
            out.extend_from_slice(&[0, 0, 0, 0]);
            continue;
        }
        let b = (px[0] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let g = (px[1] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let r = (px[2] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        // Boost saturation & brighten midtones for luminous dark-mode icon feel
        let nr = (lum + (r - lum) * 1.24 + 0.05).clamp(0.0, 1.0);
        let ng = (lum + (g - lum) * 1.24 + 0.05).clamp(0.0, 1.0);
        let nb = (lum + (b - lum) * 1.24 + 0.06).clamp(0.0, 1.0);
        let pa = px[3];
        out.extend_from_slice(&[
            (nb * a * 255.0).round().clamp(0.0, 255.0) as u8,
            (ng * a * 255.0).round().clamp(0.0, 255.0) as u8,
            (nr * a * 255.0).round().clamp(0.0, 255.0) as u8,
            pa,
        ]);
    }
    out
}

/// macOS Tahoe 26 **Clear** (Liquid Glass) icon style (`dock_05m55s.png` / `dock_05m50s.png`):
/// luminous frosted-white crystal monochrome silhouette with etched shading depth.
pub fn convert_bgra_to_clear_glass(src: &[u8], is_dark: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(src.len());
    for px in src.chunks_exact(4) {
        let a = px[3] as f32 / 255.0;
        if a <= 0.001 {
            out.extend_from_slice(&[0, 0, 0, 0]);
            continue;
        }
        let b = (px[0] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let g = (px[1] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let r = (px[2] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let lum = (0.2126 * r + 0.7152 * g + 0.0722 * b).clamp(0.0, 1.0);
        // Sculpted crystal frosted-white shading: preserve internal luminance hierarchy!
        let v = if is_dark {
            (0.62 + lum.powf(0.85) * 0.38).clamp(0.0, 1.0)
        } else {
            (0.66 + lum.powf(0.82) * 0.34).clamp(0.0, 1.0)
        };
        let na = (a * (0.72 + lum * 0.24)).clamp(0.0, 0.96);

        let pa = (na * 255.0).round().clamp(0.0, 255.0) as u8;
        let pb = (v * na * 255.0).round().clamp(0.0, 255.0) as u8;
        let pg = ((v * 0.99) * na * 255.0).round().clamp(0.0, 255.0) as u8;
        let pr = ((v * 0.96) * na * 255.0).round().clamp(0.0, 255.0) as u8;
        out.extend_from_slice(&[pb, pg, pr, pa]);
    }
    out
}

/// macOS Tahoe 26 **Tinted** icon style (`dock_06m05s.png`): translucent crystal icon with
/// luminous white-tinted highlights harmonized with the active System Accent color.
pub fn convert_bgra_to_tinted_glass(src: &[u8], accent_rgb: (u8, u8, u8), is_dark: bool) -> Vec<u8> {
    let ar = accent_rgb.0 as f32 / 255.0;
    let ag = accent_rgb.1 as f32 / 255.0;
    let ab = accent_rgb.2 as f32 / 255.0;

    let mut out = Vec::with_capacity(src.len());
    for px in src.chunks_exact(4) {
        let a = px[3] as f32 / 255.0;
        if a <= 0.001 {
            out.extend_from_slice(&[0, 0, 0, 0]);
            continue;
        }
        let b = (px[0] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let g = (px[1] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let r = (px[2] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let lum = (0.2126 * r + 0.7152 * g + 0.0722 * b).clamp(0.0, 1.0);

        let lift = if is_dark { 0.48 } else { 0.42 };
        let hi = (lift + lum.powf(0.85) * (1.0 - lift)).clamp(0.0, 1.0);
        let nr = (ar * 0.36 + hi * (0.64 + 0.36 * ar)).clamp(0.0, 1.0);
        let ng = (ag * 0.36 + hi * (0.64 + 0.36 * ag)).clamp(0.0, 1.0);
        let nb = (ab * 0.36 + hi * (0.64 + 0.36 * ab)).clamp(0.0, 1.0);
        let na = (a * (0.76 + lum * 0.22)).clamp(0.0, 0.96);

        let pa = (na * 255.0).round().clamp(0.0, 255.0) as u8;
        let pb = (nb * na * 255.0).round().clamp(0.0, 255.0) as u8;
        let pg = (ng * na * 255.0).round().clamp(0.0, 255.0) as u8;
        let pr = (nr * na * 255.0).round().clamp(0.0, 255.0) as u8;
        out.extend_from_slice(&[pb, pg, pr, pa]);
    }
    out
}

pub const fn colorref(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}
