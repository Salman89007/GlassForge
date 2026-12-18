use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT,
    D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap, ID2D1DCRenderTarget, ID2D1Factory, ID2D1LinearGradientBrush,
    ID2D1SolidColorBrush, D2D1_BITMAP_PROPERTIES, D2D1_DRAW_TEXT_OPTIONS_CLIP,
    D2D1_EXTEND_MODE_CLAMP, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT,
    D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
    D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT,
    DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT, DWRITE_TEXT_ALIGNMENT,
    DWRITE_WORD_WRAPPING_NO_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDIBits, SelectObject,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ, SRCCOPY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DrawIconEx, GetIconInfo, DI_NORMAL, HICON, ICONINFO,
};

use crate::GlassConfig;

/// Reusable Direct2D + DirectWrite 32-bit premultiplied ARGB offscreen canvas.
/// Blits cleanly onto `DwmExtendFrameIntoClientArea(-1)` windows while preserving
/// exact per-pixel alpha over live Windows 11 DWM Acrylic blur.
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

    pub fn solid_brush(&self, r: f32, g: f32, b: f32, a: f32) -> windows::core::Result<ID2D1SolidColorBrush> {
        unsafe { self.rt.CreateSolidColorBrush(&D2D1_COLOR_F { r, g, b, a }, None) }
    }

    pub fn vertical_gradient(
        &self,
        top_y: f32,
        bottom_y: f32,
        stops: &[D2D1_GRADIENT_STOP],
    ) -> windows::core::Result<ID2D1LinearGradientBrush> {
        unsafe {
            let collection = self.rt.CreateGradientStopCollection(
                stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            )?;
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: 0.0, y: top_y },
                endPoint: D2D_POINT_2F { x: 0.0, y: bottom_y },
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

    /// Renders a multi-layer macOS Tahoe Liquid Glass panel (translucent fill + specular top
    /// refraction rim + lower glass bounce + luminous outer bevel).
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
            1.45
        } else {
            1.0
        };
        let base_alpha = ((eff_opacity as f32 / 100.0) * 0.42 * surface_alpha_boost * contrast_mul)
            .clamp(0.10, 0.90);
        let blur_sheen = ((config.blur_sigma as f32 / 48.0) * 0.16).clamp(0.03, 0.20);
        let rim_scale = (config.specular_rim_pct as f32 / 55.0).clamp(0.15, 1.55);

        let r = pr as f32 / 255.0;
        let g = pg as f32 / 255.0;
        let b = pb as f32 / 255.0;

        // 1. Base translucent tint plate
        if let Ok(fill) = self.solid_brush(r, g, b, base_alpha) {
            unsafe {
                self.rt.FillRoundedRectangle(&rr, &fill);
            }
        }

        // 2. Curved Liquid Glass specular top refraction sheen + bottom bounce
        let top_sheen = (if is_dark {
            0.16 + blur_sheen * 0.5
        } else {
            0.40 + blur_sheen * 0.7
        } * rim_scale)
            .clamp(0.02, 0.78);
        let mid_sheen = if is_dark { 0.02 } else { 0.05 };
        let bottom_bounce = (if is_dark { 0.08 } else { 0.16 } * rim_scale).clamp(0.01, 0.35);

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
                position: 0.36,
                color: D2D1_COLOR_F {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                    a: mid_sheen,
                },
            },
            D2D1_GRADIENT_STOP {
                position: 0.82,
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
                    r: 1.0,
                    g: 1.0,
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

        // 3. Outer specular glass rim highlight (top brighter than bottom)
        let rim_top_a = (if is_dark { 0.32 } else { 0.68 } * rim_scale).clamp(0.05, 0.90);
        let rim_bot_a = (if is_dark { 0.12 } else { 0.28 } * rim_scale).clamp(0.03, 0.45);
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
                position: 1.0,
                color: D2D1_COLOR_F {
                    r: 1.0,
                    g: 1.0,
                    b: 1.0,
                    a: rim_bot_a,
                },
            },
        ];
        let inset_rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: rect.left + 0.75,
                top: rect.top + 0.75,
                right: rect.right - 0.75,
                bottom: rect.bottom - 0.75,
            },
            radiusX: (radius - 0.75).max(0.0),
            radiusY: (radius - 0.75).max(0.0),
        };
        if let Ok(rim_grad) = self.vertical_gradient(rect.top, rect.bottom, &rim_stops) {
            unsafe {
                self.rt.DrawRoundedRectangle(&inset_rr, &rim_grad, 1.2, None);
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

        // Check whether the icon wrote real alpha values; if every alpha byte is 0
        // (legacy 24-bit icon), recover alpha from ICONINFO mask or non-zero RGB.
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
            // Premultiply RGB by alpha for Direct2D `D2D1_ALPHA_MODE_PREMULTIPLIED`
            for px in pixels.chunks_exact_mut(4) {
                let a = px[3] as u32;
                px[0] = ((px[0] as u32 * a) / 255) as u8;
                px[1] = ((px[1] as u32 * a) / 255) as u8;
                px[2] = ((px[2] as u32 * a) / 255) as u8;
            }
        }

        // Verify icon isn't completely blank
        if pixels.chunks_exact(4).all(|px| px[3] == 0) {
            return None;
        }

        Some(pixels)
    }
}

/// Converts a color icon BGRA buffer into a Tahoe Clear Glass frosted monochrome icon plate
/// (preserving silhouette & luminance detail while harmonizing into translucent liquid glass).
pub fn convert_bgra_to_clear_glass(src: &[u8], is_dark: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(src.len());
    for px in src.chunks_exact(4) {
        let a = px[3] as f32 / 255.0;
        if a <= 0.001 {
            out.extend_from_slice(&[0, 0, 0, 0]);
            continue;
        }
        // Unpremultiply to compute perceptual luminance
        let b = (px[0] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let g = (px[1] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let r = (px[2] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;

        let (nr, ng, nb, na) = if is_dark {
            // Luminous frosted crystal silhouette on dark glass
            let v = (0.72 + lum * 0.28).clamp(0.0, 1.0);
            (v, v, v, a * 0.90)
        } else {
            // Crisp dark-slate tinted glass engraving with subtle depth
            let v = (0.10 + lum * 0.28).clamp(0.0, 1.0);
            (v * 0.96, v * 1.02, v * 1.0, a * 0.88)
        };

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
