use super::PhoneWindow;
use chrono::Local;
use tracing::{info, warn};

impl PhoneWindow {
    pub(crate) fn save_screenshot(&self) -> Option<String> {
        let Some(frame) = &self.last_frame else {
            warn!("No frame available to save screenshot");
            return None;
        };
        let out_dir = idock_core::platform_paths::screenshots_dir();
        if let Err(e) = std::fs::create_dir_all(&out_dir) {
            warn!(
                "Failed to create screenshots directory {}: {e}",
                out_dir.display()
            );
            return None;
        }
        let out_path = out_dir.join(format!(
            "idock-screenshot-{}.png",
            Local::now().format("%Y%m%d-%H%M%S")
        ));
        let filename = out_path.display().to_string();
        let rgba_owned;
        let rgba_slice: &[u8] = match frame.format {
            idock_core::PixelFormat::Rgba8 => &frame.data,
            idock_core::PixelFormat::Nv12 => {
                rgba_owned = nv12_to_rgba8(&frame.data, frame.width, frame.height);
                &rgba_owned
            }
        };
        match image::save_buffer(
            &out_path,
            rgba_slice,
            frame.width,
            frame.height,
            image::ColorType::Rgba8,
        ) {
            Ok(()) => {
                info!("Saved screenshot to {filename}");
                Some(filename)
            }
            Err(e) => {
                warn!("Failed to save screenshot: {e}");
                None
            }
        }
    }

}

pub(super) fn nv12_to_rgba8(nv12: &[u8], width: u32, height: u32) -> Vec<u8> {
    let w = width as usize;
    let h = height as usize;
    let y_len = w * h;
    let mut out = vec![255u8; w * h * 4];
    if nv12.len() < y_len + (w * (h / 2)) {
        return out;
    }
    let uv_plane = &nv12[y_len..];
    for y in 0..h {
        let uv_row = (y / 2) * w;
        for x in 0..w {
            let y_val = nv12[y * w + x] as f32 / 255.0;
            let uv_idx = uv_row + (x & !1);
            let u = uv_plane[uv_idx] as f32 / 255.0 - 0.5;
            let v = uv_plane[uv_idx + 1] as f32 / 255.0 - 0.5;
            let r = (y_val + 1.5748 * v).clamp(0.0, 1.0);
            let g = (y_val - 0.187324 * u - 0.468124 * v).clamp(0.0, 1.0);
            let b = (y_val + 1.8556 * u).clamp(0.0, 1.0);
            let dst = (y * w + x) * 4;
            out[dst] = (r * 255.0).round() as u8;
            out[dst + 1] = (g * 255.0).round() as u8;
            out[dst + 2] = (b * 255.0).round() as u8;
            out[dst + 3] = 255;
        }
    }
    out
}
