use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION");
    println!("cargo:rerun-if-env-changed=IDOCK_EXPORT_ICO_PATH");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let pkg_ver = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".to_string());
    let mut parts = pkg_ver.split('.').map(|s| s.parse::<u16>().unwrap_or(0));
    let v_maj = parts.next().unwrap_or(0);
    let v_min = parts.next().unwrap_or(1);
    let v_pat = parts.next().unwrap_or(0);
    let file_ver_comma = format!("{v_maj},{v_min},{v_pat},0");
    let file_ver_dot = format!("{v_maj}.{v_min}.{v_pat}.0");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let ico_path = out_dir.join("idock.ico");
    let rc_path = out_dir.join("idock.rc");
    let res_obj = out_dir.join("idock_res.o");

    // Generate crisp 32x32 + 64x64 + 128x128 32-bit RGBA BMP-encoded Windows ICO (zero external crates)
    let ico_bytes = build_windows_ico(&[32, 64, 128]);
    if fs::write(&ico_path, &ico_bytes).is_err() {
        return;
    }
    if let Ok(export_ico) = env::var("IDOCK_EXPORT_ICO_PATH") {
        let p = PathBuf::from(export_ico);
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&p, &ico_bytes);
    }

    let ico_escaped = ico_path.to_string_lossy().replace('\\', "/");
    let rc_content = format!(
        r#"1 ICON "{ico_escaped}"

1 VERSIONINFO
FILEVERSION {file_ver_comma}
PRODUCTVERSION {file_ver_comma}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "CompanyName", "phohoccode\0"
            VALUE "FileDescription", "iDock - iPhone Desktop Controller by phohoccode\0"
            VALUE "FileVersion", "{file_ver_dot}\0"
            VALUE "InternalName", "idock\0"
            VALUE "LegalCopyright", "Copyright (c) phohoccode (MIT / Apache-2.0)\0"
            VALUE "OriginalFilename", "idock.exe\0"
            VALUE "ProductName", "iDock\0"
            VALUE "ProductVersion", "{pkg_ver}\0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0409, 1200
    END
END
"#
    );
    if fs::write(&rc_path, rc_content).is_err() {
        return;
    }

    // Compile resource object with MinGW windres (present in Scoop MinGW on Windows GNU)
    let status = Command::new("windres")
        .arg(&rc_path)
        .arg("-O")
        .arg("coff")
        .arg("-o")
        .arg(&res_obj)
        .status();

    if let Ok(st) = status {
        if st.success() {
            println!("cargo:rustc-link-arg={}", res_obj.display());
        }
    }
}

/// Builds a valid standard Windows ICO containing 32-bit BGRA DIB images (supported by every
/// Windows version from XP through Windows 11 with zero external encoder dependencies).
fn build_windows_ico(sizes: &[u32]) -> Vec<u8> {
    let mut images: Vec<(u32, Vec<u8>)> = sizes
        .iter()
        .map(|&s| (s, build_dib_bgra_image(s)))
        .collect();

    let count = images.len() as u16;
    let mut out = Vec::new();
    // ICONDIR header (6 bytes)
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type = 1 (ICO)
    out.extend_from_slice(&count.to_le_bytes());

    let mut offset = 6u32 + (images.len() as u32) * 16;
    for (s, dib) in &images {
        let dim = if *s >= 256 { 0u8 } else { *s as u8 };
        out.push(dim); // width
        out.push(dim); // height
        out.push(0); // color count
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bit count
        out.extend_from_slice(&(dib.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += dib.len() as u32;
    }

    for (_, dib) in images.drain(..) {
        out.extend_from_slice(&dib);
    }
    out
}

fn build_dib_bgra_image(size: u32) -> Vec<u8> {
    let rgba = render_icon_rgba(size);
    let mask_row_bytes = ((size + 31) / 32) * 4;
    let mask_size = (mask_row_bytes * size) as usize;
    let pixel_bytes = (size * size * 4) as usize;

    let mut dib = Vec::with_capacity(40 + pixel_bytes + mask_size);
    // BITMAPINFOHEADER (40 bytes) — height is 2*size (XOR + AND masks)
    dib.extend_from_slice(&40u32.to_le_bytes());
    dib.extend_from_slice(&(size as i32).to_le_bytes());
    dib.extend_from_slice(&((size * 2) as i32).to_le_bytes());
    dib.extend_from_slice(&1u16.to_le_bytes());
    dib.extend_from_slice(&32u16.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    dib.extend_from_slice(&(pixel_bytes as u32).to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());

    // Bottom-up BGRA rows
    for y in (0..size).rev() {
        for x in 0..size {
            let idx = ((y * size + x) * 4) as usize;
            dib.push(rgba[idx + 2]); // B
            dib.push(rgba[idx + 1]); // G
            dib.push(rgba[idx]);     // R
            dib.push(rgba[idx + 3]); // A
        }
    }

    // AND mask (all 0 = rely on 32-bit alpha channel)
    dib.resize(dib.len() + mask_size, 0u8);
    dib
}

fn render_icon_rgba(size: u32) -> Vec<u8> {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let s = size as f32;

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;

            let d_bg = sd_rbox(u, v, 0.5, 0.5, 0.46, 0.46, 0.20);
            let bg_mask = smooth_mask(d_bg, 0.018);
            if bg_mask <= 0.001 {
                continue;
            }

            let mut r = lerp(18.0, 10.0, v);
            let mut g = lerp(24.0, 14.0, v);
            let mut b = lerp(38.0, 24.0, v);

            let dist_c = ((u - 0.5).powi(2) + (v - 0.48).powi(2)).sqrt();
            let glow = (1.0 - (dist_c / 0.44).clamp(0.0, 1.0)).powi(2) * 0.42;
            r += 16.0 * glow;
            g += 120.0 * glow;
            b += 255.0 * glow;

            let d_phone = sd_rbox(u, v, 0.5, 0.5, 0.215, 0.375, 0.068);
            let phone_mask = smooth_mask(d_phone, 0.014);
            if phone_mask > 0.001 {
                let rim = smoothstep(-0.026, -0.002, d_phone);
                r = lerp(r, lerp(16.0, 138.0, rim), phone_mask);
                g = lerp(g, lerp(18.0, 146.0, rim), phone_mask);
                b = lerp(b, lerp(24.0, 162.0, rim), phone_mask);
            }

            let d_scr = sd_rbox(u, v, 0.5, 0.5, 0.180, 0.340, 0.048);
            let scr_mask = smooth_mask(d_scr, 0.012);
            if scr_mask > 0.001 {
                let sv = ((v - 0.16) / 0.68).clamp(0.0, 1.0);
                let su = ((u - 0.32) / 0.36).clamp(0.0, 1.0);
                r = lerp(r, lerp(10.0, 88.0, sv) + su * 22.0, scr_mask);
                g = lerp(g, lerp(168.0, 86.0, sv) + (1.0 - su) * 35.0, scr_mask);
                b = lerp(b, lerp(255.0, 235.0, sv), scr_mask);

                let d_di = sd_rbox(u, v, 0.5, 0.215, 0.052, 0.016, 0.014);
                let di_mask = smooth_mask(d_di, 0.010);
                r = lerp(r, 8.0, di_mask);
                g = lerp(g, 10.0, di_mask);
                b = lerp(b, 14.0, di_mask);

                let d_hb = sd_rbox(u, v, 0.5, 0.795, 0.062, 0.009, 0.008);
                let hb_mask = smooth_mask(d_hb, 0.009) * 0.88;
                r = lerp(r, 255.0, hb_mask);
                g = lerp(g, 255.0, hb_mask);
                b = lerp(b, 255.0, hb_mask);
            }

            let idx = ((y * size + x) * 4) as usize;
            rgba[idx] = r.clamp(0.0, 255.0) as u8;
            rgba[idx + 1] = g.clamp(0.0, 255.0) as u8;
            rgba[idx + 2] = b.clamp(0.0, 255.0) as u8;
            rgba[idx + 3] = (bg_mask * 255.0).clamp(0.0, 255.0) as u8;
        }
    }
    rgba
}

fn sd_rbox(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32, r: f32) -> f32 {
    let qx = (px - cx).abs() - (hx - r);
    let qy = (py - cy).abs() - (hy - r);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn smooth_mask(d: f32, aa: f32) -> f32 {
    1.0 - smoothstep(-aa, aa, d)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
