use super::PhoneWindow;
use chrono::Local;
use idock_core::{ColorRange, PixelFormat, VideoFrame};
use tracing::{info, warn};

pub(crate) const CARD_THUMB_WIDTH: u32 = 72;
pub(crate) const CARD_THUMB_HEIGHT: u32 = 124;

impl PhoneWindow {
    /// Downsamples the latest CPU-side `VideoFrame` into a `72x124` RGBA8 thumbnail for the
    /// Control Hub device card without any synchronous GPU readback (< 0.15 ms).
    pub(crate) fn capture_card_thumbnail(&self) -> Option<(u64, u32, u32, Vec<u8>)> {
        let frame = self.last_frame.as_ref()?;
        if frame.width < 2 || frame.height < 2 {
            return None;
        }
        let (w, h, rgba) =
            downsample_frame_to_card_rgba(frame, CARD_THUMB_WIDTH, CARD_THUMB_HEIGHT);
        Some((frame.frame_seq, w, h, rgba))
    }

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
                rgba_owned = nv12_to_rgba8(
                    &frame.data,
                    frame.width,
                    frame.height,
                    frame.nv12_row_stride(),
                    frame.meta.color_range,
                );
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

/// Fast direct downsample from NV12 (strided, BT.709 Limited/Full) or RGBA8 into a compact
/// portrait card thumbnail (`72x124`).
/// - Portrait frames (`src_h >= src_w`): aspect-fill center-crop cleanly into `dst_w x dst_h`.
/// - Landscape frames (`src_w > src_h`): aspect-fit letterbox onto a dark OLED backdrop so
///   landscape video/games are never cropped off at the sides.
pub(crate) fn downsample_frame_to_card_rgba(
    frame: &VideoFrame,
    dst_w: u32,
    dst_h: u32,
) -> (u32, u32, Vec<u8>) {
    let dw = dst_w.max(2) as usize;
    let dh = dst_h.max(2) as usize;
    let sw = frame.width.max(2) as usize;
    let sh = frame.height.max(2) as usize;
    let mut out = vec![0u8; dw * dh * 4];
    // Dark OLED letterbox fill (14, 16, 22, 255)
    for px in out.chunks_exact_mut(4) {
        px[0] = 14;
        px[1] = 16;
        px[2] = 22;
        px[3] = 255;
    }

    let is_landscape = sw > sh;
    let (draw_x0, draw_y0, draw_w, draw_h, src_x0, src_y0, src_crop_w, src_crop_h) = if is_landscape
    {
        // Aspect-fit (contain) landscape frame inside portrait card without side clipping
        let scale = (dw as f64 / sw as f64).min(dh as f64 / sh as f64);
        let fit_w = ((sw as f64 * scale).round() as usize).clamp(1, dw);
        let fit_h = ((sh as f64 * scale).round() as usize).clamp(1, dh);
        let off_x = (dw - fit_w) / 2;
        let off_y = (dh - fit_h) / 2;
        (off_x, off_y, fit_w, fit_h, 0.0, 0.0, sw as f64, sh as f64)
    } else {
        // Aspect-fill (cover) portrait frame with center-crop
        let dst_aspect = dw as f64 / dh as f64;
        let src_aspect = sw as f64 / sh as f64;
        if src_aspect > dst_aspect {
            let crop_w = (sh as f64 * dst_aspect).clamp(1.0, sw as f64);
            let off_x = (sw as f64 - crop_w) * 0.5;
            (0, 0, dw, dh, off_x, 0.0, crop_w, sh as f64)
        } else {
            let crop_h = (sw as f64 / dst_aspect).clamp(1.0, sh as f64);
            let off_y = (sh as f64 - crop_h) * 0.5;
            (0, 0, dw, dh, 0.0, off_y, sw as f64, crop_h)
        }
    };

    match frame.format {
        PixelFormat::Rgba8 => {
            if frame.data.len() < sw * sh * 4 {
                return (dw as u32, dh as u32, out);
            }
            for dy in 0..draw_h {
                let sy = ((src_y0 + (dy as f64 + 0.5) * src_crop_h / draw_h as f64) as usize)
                    .min(sh - 1);
                for dx in 0..draw_w {
                    let sx = ((src_x0 + (dx as f64 + 0.5) * src_crop_w / draw_w as f64) as usize)
                        .min(sw - 1);
                    let src_idx = (sy * sw + sx) * 4;
                    let dst_idx = ((draw_y0 + dy) * dw + (draw_x0 + dx)) * 4;
                    out[dst_idx..dst_idx + 4].copy_from_slice(&frame.data[src_idx..src_idx + 4]);
                }
            }
        }
        PixelFormat::Nv12 => {
            let st = frame.nv12_row_stride().max(frame.width) as usize;
            let y_len = st * sh;
            if frame.data.len() < y_len + st * (sh / 2) {
                return (dw as u32, dh as u32, out);
            }
            let uv_plane = &frame.data[y_len..];
            let is_limited = frame.meta.color_range == ColorRange::Limited;
            for dy in 0..draw_h {
                let sy = ((src_y0 + (dy as f64 + 0.5) * src_crop_h / draw_h as f64) as usize)
                    .min(sh - 1);
                let y_row = sy * st;
                let uv_row = (sy / 2) * st;
                for dx in 0..draw_w {
                    let sx = ((src_x0 + (dx as f64 + 0.5) * src_crop_w / draw_w as f64) as usize)
                        .min(sw - 1);
                    let y_raw = frame.data[y_row + sx] as f32 / 255.0;
                    let uv_idx = uv_row + (sx & !1);
                    let u_raw = uv_plane[uv_idx] as f32 / 255.0;
                    let v_raw = uv_plane[uv_idx + 1] as f32 / 255.0;
                    let (y_val, u, v) = if is_limited {
                        (
                            (y_raw - (16.0 / 255.0)) * (255.0 / 219.0),
                            (u_raw - (128.0 / 255.0)) * (255.0 / 224.0),
                            (v_raw - (128.0 / 255.0)) * (255.0 / 224.0),
                        )
                    } else {
                        (y_raw, u_raw - 0.5, v_raw - 0.5)
                    };
                    let r = (y_val + 1.5748 * v).clamp(0.0, 1.0);
                    let g = (y_val - 0.187324 * u - 0.468124 * v).clamp(0.0, 1.0);
                    let b = (y_val + 1.8556 * u).clamp(0.0, 1.0);
                    let dst_idx = ((draw_y0 + dy) * dw + (draw_x0 + dx)) * 4;
                    out[dst_idx] = (r * 255.0).round() as u8;
                    out[dst_idx + 1] = (g * 255.0).round() as u8;
                    out[dst_idx + 2] = (b * 255.0).round() as u8;
                    out[dst_idx + 3] = 255;
                }
            }
        }
    }

    (dw as u32, dh as u32, out)
}

pub(super) fn nv12_to_rgba8(
    nv12: &[u8],
    width: u32,
    height: u32,
    stride: u32,
    color_range: idock_core::ColorRange,
) -> Vec<u8> {
    let w = width as usize;
    let h = height as usize;
    let st = stride.max(width) as usize;
    let y_len = st * h;
    let mut out = vec![255u8; w * h * 4];
    if nv12.len() < y_len + (st * (h / 2)) {
        return out;
    }
    let is_limited = color_range == idock_core::ColorRange::Limited;
    let uv_plane = &nv12[y_len..];
    for y in 0..h {
        let y_row = y * st;
        let uv_row = (y / 2) * st;
        for x in 0..w {
            let y_raw = nv12[y_row + x] as f32 / 255.0;
            let uv_idx = uv_row + (x & !1);
            let u_raw = uv_plane[uv_idx] as f32 / 255.0;
            let v_raw = uv_plane[uv_idx + 1] as f32 / 255.0;
            let (y_val, u, v) = if is_limited {
                (
                    (y_raw - (16.0 / 255.0)) * (255.0 / 219.0),
                    (u_raw - (128.0 / 255.0)) * (255.0 / 224.0),
                    (v_raw - (128.0 / 255.0)) * (255.0 / 224.0),
                )
            } else {
                (y_raw, u_raw - 0.5, v_raw - 0.5)
            };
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_strided_256b_aligned_nv12_to_rgba8_without_row_skew() {
        let (w, h, stride) = (16u32, 8u32, 256u32);
        let st = stride as usize;
        let y_len = st * h as usize;
        let uv_len = st * (h as usize / 2);
        let mut nv12 = vec![0u8; y_len + uv_len];
        // Fill visible area with neutral bright gray (Y=200, U=128, V=128) and poison padding
        for y in 0..h as usize {
            nv12[y * st..y * st + w as usize].fill(200);
            nv12[y * st + w as usize..(y + 1) * st].fill(0x11);
        }
        for y in 0..(h as usize / 2) {
            let base = y_len + y * st;
            nv12[base..base + w as usize].fill(128);
            nv12[base + w as usize..base + st].fill(0xFF);
        }
        let rgba = nv12_to_rgba8(&nv12, w, h, stride, idock_core::ColorRange::Full);
        assert_eq!(rgba.len(), (w * h * 4) as usize);
        for px in rgba.chunks_exact(4) {
            assert!((px[0] as i32 - 200).abs() <= 2);
            assert!((px[1] as i32 - 200).abs() <= 2);
            assert!((px[2] as i32 - 200).abs() <= 2);
            assert_eq!(px[3], 255);
        }
    }

    #[test]
    fn converts_bt709_limited_range_420v_pure_black_and_white_accurately() {
        let (w, h, stride) = (4u32, 4u32, 4u32);
        let mut nv12 = vec![128u8; (w * h * 3 / 2) as usize];
        // Top half Y=16 (limited pure black), bottom half Y=235 (limited pure white), U=V=128
        nv12[..8].fill(16);
        nv12[8..16].fill(235);
        let rgba = nv12_to_rgba8(&nv12, w, h, stride, idock_core::ColorRange::Limited);
        for px in rgba[..8 * 4].chunks_exact(4) {
            assert_eq!(px, &[0, 0, 0, 255], "420v Y=16 must map to pure OLED black");
        }
        for px in rgba[8 * 4..].chunks_exact(4) {
            assert_eq!(
                px,
                &[255, 255, 255, 255],
                "420v Y=235 must map to pure white"
            );
        }
    }

    #[test]
    fn card_thumbnail_handles_strided_portrait_and_letterboxes_landscape_nv12() {
        // 1. Portrait 108x240 with 256-byte stride padding & BT.709 Limited pure white (Y=235, UV=128)
        let (pw, ph, pst) = (108u32, 240u32, 256u32);
        let py_len = (pst * ph) as usize;
        let mut p_nv12 = vec![0x11u8; py_len + (pst * (ph / 2)) as usize];
        for y in 0..ph as usize {
            p_nv12[y * pst as usize..y * pst as usize + pw as usize].fill(235);
        }
        for y in 0..(ph as usize / 2) {
            let base = py_len + y * pst as usize;
            p_nv12[base..base + pw as usize].fill(128);
        }
        let portrait = VideoFrame {
            width: pw,
            height: ph,
            stride: pst,
            format: PixelFormat::Nv12,
            pts_us: 0,
            frame_seq: 1,
            meta: idock_core::FrameMeta {
                color_range: ColorRange::Limited,
                ..Default::default()
            },
            data: idock_core::PooledBytes::from_vec(p_nv12),
        };
        let (tw, th, p_rgba) =
            downsample_frame_to_card_rgba(&portrait, CARD_THUMB_WIDTH, CARD_THUMB_HEIGHT);
        assert_eq!((tw, th), (72, 124));
        assert_eq!(p_rgba.len(), 72 * 124 * 4);
        assert_eq!(&p_rgba[0..4], &[255, 255, 255, 255]);

        // 2. Landscape 240x108 pure white -> MUST letterbox top/bottom rows with OLED dark (14,16,22)
        //    and keep center pixels pure white (never cropping landscape sides off!).
        let (lw, lh, lst) = (240u32, 108u32, 256u32);
        let ly_len = (lst * lh) as usize;
        let mut l_nv12 = vec![128u8; ly_len + (lst * (lh / 2)) as usize];
        for y in 0..lh as usize {
            l_nv12[y * lst as usize..y * lst as usize + lw as usize].fill(235);
        }
        let landscape = VideoFrame {
            width: lw,
            height: lh,
            stride: lst,
            format: PixelFormat::Nv12,
            pts_us: 0,
            frame_seq: 2,
            meta: idock_core::FrameMeta {
                color_range: ColorRange::Limited,
                ..Default::default()
            },
            data: idock_core::PooledBytes::from_vec(l_nv12),
        };
        let (_, _, l_rgba) =
            downsample_frame_to_card_rgba(&landscape, CARD_THUMB_WIDTH, CARD_THUMB_HEIGHT);
        assert_eq!(
            &l_rgba[0..4],
            &[14, 16, 22, 255],
            "top bar must be OLED dark letterbox"
        );
        let center_idx = ((62 * 72) + 36) * 4;
        assert_eq!(&l_rgba[center_idx..center_idx + 4], &[255, 255, 255, 255]);
    }
}
