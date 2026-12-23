use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=../../assets/app.manifest");
    println!("cargo:rerun-if-changed=../../assets/macos_mesh.jpg");
    println!("cargo:rerun-if-changed=../../assets/tahoe_wallpaper.png");
    println!("cargo:rerun-if-changed=../../assets/tahoe_wave.jpg");

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let ico_path = out_dir.join("glassforge.ico");
    let ico_bytes = generate_glassforge_ico(64);
    fs::write(&ico_path, &ico_bytes).expect("write glassforge.ico");

    // Also save copy under assets/glassforge.ico for documentation/distribution
    let asset_ico = PathBuf::from("../../assets/glassforge.ico");
    let _ = fs::write(&asset_ico, &ico_bytes);

    let mut res = winres::WindowsResource::new();
    res.set_icon(ico_path.to_str().expect("ico path utf8"));
    res.set_manifest_file("../../assets/app.manifest");
    res.set("ProductName", "GlassForge");
    res.set("ProductVersion", "3.0.0.0");
    res.set("FileVersion", "3.0.0.0");
    res.set(
        "FileDescription",
        "GlassForge v3.0.0 - Authentic macOS Desktop & Liquid Glass for Windows 11",
    );
    res.set("OriginalFilename", "GlassForge.exe");
    res.set("CompanyName", "Salman89007");
    res.set("LegalCopyright", "MIT License - Copyright (c) 2026 Salman89007");
    if let Err(e) = res.compile() {
        println!("cargo:warning=winres compile warning: {e}");
    }
}

/// Generates a clean 64x64 Tahoe Blue Liquid Glass layers icon packaged as a PNG-in-ICO file.
fn generate_glassforge_ico(size: u32) -> Vec<u8> {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let sf = size as f32;
    let radius = sf * 0.22;

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let sdf = rounded_rect_sdf(fx - sf * 0.5, fy - sf * 0.5, sf * 0.44, sf * 0.44, radius);
            if sdf <= 0.75 {
                let edge_alpha = (0.75 - sdf).clamp(0.0, 1.0);
                let t = fy / sf;
                // Tahoe 26 Liquid Glass Blue gradient (#007AFF -> #0051D5) + top specular sheen
                let mut r = 10.0 - t * 10.0;
                let mut g = 132.0 - t * 44.0;
                let mut b = 255.0 - t * 38.0;

                if t < 0.35 {
                    let sheen = (1.0 - t / 0.35) * 48.0;
                    r += sheen;
                    g += sheen;
                    b += sheen;
                }

                // Crisp rim highlight
                if sdf > -1.6 && sdf <= 0.2 {
                    r += 70.0;
                    g += 85.0;
                    b += 72.0;
                }

                // Stacked Liquid Glass layers emblem in white
                let nx = (fx / sf) - 0.5;
                let ny = (fy / sf) - 0.5;
                let top_diamond = (nx.abs() * 1.45 + (ny + 0.14).abs() * 2.55) < 0.36;
                let mid_band = ((nx.abs() * 1.45 + (ny - 0.02).abs() * 2.55) < 0.36)
                    && ((nx.abs() * 1.45 + (ny - 0.02).abs() * 2.55) > 0.23)
                    && ny > -0.02;
                let bot_band = ((nx.abs() * 1.45 + (ny - 0.15).abs() * 2.55) < 0.36)
                    && ((nx.abs() * 1.45 + (ny - 0.15).abs() * 2.55) > 0.23)
                    && ny > 0.11;

                if top_diamond {
                    r = 250.0;
                    g = 253.0;
                    b = 250.0;
                } else if mid_band || bot_band {
                    r = 204.0;
                    g = 232.0;
                    b = 255.0;
                }

                let idx = ((y * size + x) * 4) as usize;
                rgba[idx] = r.clamp(0.0, 255.0) as u8;
                rgba[idx + 1] = g.clamp(0.0, 255.0) as u8;
                rgba[idx + 2] = b.clamp(0.0, 255.0) as u8;
                rgba[idx + 3] = (edge_alpha * 255.0) as u8;
            }
        }
    }

    let png = encode_png_rgba(size, size, &rgba);

    // ICO header (6 bytes) + 1 ICONDIRENTRY (16 bytes) + PNG payload
    let mut ico = Vec::with_capacity(22 + png.len());
    ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // type = icon
    ico.extend_from_slice(&1u16.to_le_bytes()); // count = 1
    ico.push(if size >= 256 { 0 } else { size as u8 });
    ico.push(if size >= 256 { 0 } else { size as u8 });
    ico.push(0); // color count
    ico.push(0); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // planes
    ico.extend_from_slice(&32u16.to_le_bytes()); // bpp
    ico.extend_from_slice(&(png.len() as u32).to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes()); // offset
    ico.extend_from_slice(&png);
    ico
}

fn rounded_rect_sdf(px: f32, py: f32, bx: f32, by: f32, r: f32) -> f32 {
    let qx = px.abs() - (bx - r);
    let qy = py.abs() - (by - r);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let inside = qx.max(qy).min(0.0);
    outside + inside - r
}

fn encode_png_rgba(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((h * (1 + w * 4)) as usize);
    for y in 0..h {
        raw.push(0); // filter type 0 (None)
        let row = (y * w * 4) as usize;
        raw.extend_from_slice(&rgba[row..row + (w * 4) as usize]);
    }
    let zlib = zlib_store(&raw);

    let mut out = Vec::new();
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(6); // RGBA
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
    push_png_chunk(&mut out, b"IHDR", &ihdr);
    push_png_chunk(&mut out, b"IDAT", &zlib);
    push_png_chunk(&mut out, b"IEND", &[]);
    out
}

fn push_png_chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(data);
    let mut crc = 0xFFFF_FFFFu32;
    for &b in tag.iter().chain(data.iter()) {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if (crc & 1) != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}

fn zlib_store(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + 64);
    out.push(0x78);
    out.push(0x01);
    let mut offset = 0usize;
    while offset < data.len() {
        let chunk_len = (data.len() - offset).min(65535);
        let is_final = offset + chunk_len >= data.len();
        out.push(if is_final { 1 } else { 0 });
        let len_u16 = chunk_len as u16;
        out.extend_from_slice(&len_u16.to_le_bytes());
        out.extend_from_slice(&(!len_u16).to_le_bytes());
        out.extend_from_slice(&data[offset..offset + chunk_len]);
        offset += chunk_len;
    }
    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &b in data {
        s1 = (s1 + b as u32) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    let adler = (s2 << 16) | s1;
    out.extend_from_slice(&adler.to_be_bytes());
    out
}
