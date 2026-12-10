use winit::window::Icon;

/// Generates a crisp 64x64 RGBA iDock application icon (dark rounded squircle badge +
/// Titanium iPhone Pro silhouette + vibrant Apple Blue/Cyan OLED display + Dynamic Island).
pub fn build_app_icon_rgba(size: u32) -> Vec<u8> {
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let s = size as f32;

    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;

            // Outer rounded-square app icon badge
            let d_bg = sd_rbox(u, v, 0.5, 0.5, 0.46, 0.46, 0.20);
            let bg_mask = smooth_mask(d_bg, 0.015);
            if bg_mask <= 0.001 {
                continue;
            }

            // Deep midnight gradient background
            let mut r = lerp(18.0, 10.0, v);
            let mut g = lerp(24.0, 14.0, v);
            let mut b = lerp(38.0, 24.0, v);

            // Subtle blue radial ambient glow behind phone
            let dist_c = ((u - 0.5).powi(2) + (v - 0.48).powi(2)).sqrt();
            let glow = (1.0 - (dist_c / 0.44).clamp(0.0, 1.0)).powi(2) * 0.42;
            r += 16.0 * glow;
            g += 120.0 * glow;
            b += 255.0 * glow;

            // Titanium iPhone body silhouette
            let d_phone = sd_rbox(u, v, 0.5, 0.5, 0.215, 0.375, 0.068);
            let phone_mask = smooth_mask(d_phone, 0.012);
            if phone_mask > 0.001 {
                let rim = smoothstep(-0.026, -0.002, d_phone);
                let pr = lerp(16.0, 138.0, rim);
                let pg = lerp(18.0, 146.0, rim);
                let pb = lerp(24.0, 162.0, rim);
                r = lerp(r, pr, phone_mask);
                g = lerp(g, pg, phone_mask);
                b = lerp(b, pb, phone_mask);
            }

            // Glowing Apple Blue -> Cyan -> Indigo OLED screen
            let d_scr = sd_rbox(u, v, 0.5, 0.5, 0.180, 0.340, 0.048);
            let scr_mask = smooth_mask(d_scr, 0.011);
            if scr_mask > 0.001 {
                let sv = ((v - 0.16) / 0.68).clamp(0.0, 1.0);
                let su = ((u - 0.32) / 0.36).clamp(0.0, 1.0);
                let sr = lerp(10.0, 88.0, sv) + su * 22.0;
                let sg = lerp(168.0, 86.0, sv) + (1.0 - su) * 35.0;
                let sb = lerp(255.0, 235.0, sv);
                r = lerp(r, sr, scr_mask);
                g = lerp(g, sg, scr_mask);
                b = lerp(b, sb, scr_mask);

                // Dynamic Island pill at top
                let d_di = sd_rbox(u, v, 0.5, 0.215, 0.052, 0.016, 0.014);
                let di_mask = smooth_mask(d_di, 0.009);
                r = lerp(r, 8.0, di_mask);
                g = lerp(g, 10.0, di_mask);
                b = lerp(b, 14.0, di_mask);

                // Crisp Home Indicator pill at bottom
                let d_hb = sd_rbox(u, v, 0.5, 0.795, 0.062, 0.009, 0.008);
                let hb_mask = smooth_mask(d_hb, 0.008) * 0.88;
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

pub fn create_winit_icon() -> Option<Icon> {
    let size = 64u32;
    let rgba = build_app_icon_rgba(size);
    Icon::from_rgba(rgba, size, size).ok()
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
