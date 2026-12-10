use idock_core::{Point, ScreenSize};

/// Shared normalized `[0..1]` layout geometry for the floating realistic iPhone Pro chassis.
/// Used identically by both the WGSL SDF shader (`gpu.rs`) and mouse hit-testing (`lib.rs`).
#[derive(Debug, Clone, Copy)]
pub struct PhoneFrameLayout {
    /// Outer metallic chassis bounds in normalized window UV `[0..1]`.
    pub body_x0: f32,
    pub body_x1: f32,
    pub body_y0: f32,
    pub body_y1: f32,
    /// Inner OLED screen bounds in normalized window UV `[0..1]`.
    pub screen_x0: f32,
    pub screen_x1: f32,
    pub screen_y0: f32,
    pub screen_y1: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChassisHit {
    /// Inside the active OLED screen — maps to exact iOS logical coordinates.
    Screen(u32, u32),
    /// Left Mute / Action hardware switch.
    MuteSwitch,
    /// Left Volume Up hardware button.
    VolumeUp,
    /// Left Volume Down hardware button.
    VolumeDown,
    /// Right Power / Lock hardware button.
    PowerLock,
    /// Subtle top-right close button on the floating frame (appears on hover).
    CloseButton,
    /// Anywhere on the metallic frame / black bezel (used to drag the floating iPhone window).
    BezelDrag,
    /// Transparent area outside the phone silhouette.
    Outside,
}

impl Default for PhoneFrameLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl PhoneFrameLayout {
    /// Proportions calibrated for iPhone 14/15/16 Pro with sleek ultra-thin Pro bezels
    /// and clean outer margin so slim protruding buttons & drop shadow never clip.
    pub const fn new() -> Self {
        Self {
            body_x0: 0.036,
            body_x1: 0.964,
            body_y0: 0.015,
            body_y1: 0.985,
            screen_x0: 0.066,
            screen_x1: 0.934,
            screen_y0: 0.030,
            screen_y1: 0.970,
        }
    }

    /// Ideal desktop window aspect ratio (`width / height`) so the inner OLED screen matches
    /// the exact iPhone screen aspect ratio (`~393 / 852 = 0.4613`).
    pub fn ideal_window_aspect(frame_w: u32, frame_h: u32) -> f64 {
        let screen_aspect = frame_w.max(1) as f64 / frame_h.max(1) as f64;
        let l = Self::new();
        let sw = (l.screen_x1 - l.screen_x0) as f64;
        let sh = (l.screen_y1 - l.screen_y0) as f64;
        screen_aspect * (sh / sw)
    }

    /// Maps window pixel `(wx, wy)` inside `(win_w, win_h)` to exact iOS logical screen point.
    pub fn window_to_ios(
        &self,
        wx: f64,
        wy: f64,
        win_w: u32,
        win_h: u32,
        ios_size: ScreenSize,
    ) -> Option<Point> {
        let u = (wx / win_w.max(1) as f64) as f32;
        let v = (wy / win_h.max(1) as f64) as f32;
        if u < self.screen_x0 || u > self.screen_x1 || v < self.screen_y0 || v > self.screen_y1 {
            return None;
        }
        Some(self.window_to_ios_clamped(wx, wy, win_w, win_h, ios_size))
    }

    /// Maps window pixel `(wx, wy)` to iOS logical coordinates, clamping to screen edges
    /// so live drags that travel past the bezel finish smoothly at the edge instead of snapping back.
    pub fn window_to_ios_clamped(
        &self,
        wx: f64,
        wy: f64,
        win_w: u32,
        win_h: u32,
        ios_size: ScreenSize,
    ) -> Point {
        let u = (wx / win_w.max(1) as f64) as f32;
        let v = (wy / win_h.max(1) as f64) as f32;
        let sx = ((u - self.screen_x0) / (self.screen_x1 - self.screen_x0)).clamp(0.0, 1.0) as f64;
        let sy = ((v - self.screen_y0) / (self.screen_y1 - self.screen_y0)).clamp(0.0, 1.0) as f64;
        Point::new(
            sx * ios_size.width as f64,
            sy * ios_size.height as f64,
        )
    }

    /// Classifies a click at window pixel `(wx, wy)` into OLED Screen, Side Hardware Buttons,
    /// Close Button, Bezel Drag, or Outside.
    pub fn hit_test(&self, wx: f64, wy: f64, win_w: u32, win_h: u32) -> ChassisHit {
        let u = (wx / win_w.max(1) as f64) as f32;
        let v = (wy / win_h.max(1) as f64) as f32;

        // Subtle close dot at top-right outer corner (only shown when hovering top-right corner)
        let close_cx = 0.942_f32;
        let close_cy = 0.028_f32;
        let aspect = win_w.max(1) as f32 / win_h.max(1) as f32;
        let dx_c = (u - close_cx) * aspect;
        let dy_c = v - close_cy;
        if (dx_c * dx_c + dy_c * dy_c).sqrt() <= 0.022 {
            return ChassisHit::CloseButton;
        }

        // Left side hardware buttons (Mute/Action, Volume Up, Volume Down)
        if u >= 0.002 && u <= self.body_x0 + 0.014 {
            if (0.168..=0.208).contains(&v) {
                return ChassisHit::MuteSwitch;
            }
            if (0.220..=0.295).contains(&v) {
                return ChassisHit::VolumeUp;
            }
            if (0.304..=0.378).contains(&v) {
                return ChassisHit::VolumeDown;
            }
        }

        // Right side Power / Lock button
        if u >= self.body_x1 - 0.014 && u <= 0.998 && (0.242..=0.352).contains(&v) {
            return ChassisHit::PowerLock;
        }

        // Active OLED screen
        if u >= self.screen_x0 && u <= self.screen_x1 && v >= self.screen_y0 && v <= self.screen_y1 {
            return ChassisHit::Screen(wx as u32, wy as u32);
        }

        // Outer metallic body / black bezel
        if u >= self.body_x0 && u <= self.body_x1 && v >= self.body_y0 && v <= self.body_y1 {
            return ChassisHit::BezelDrag;
        }

        ChassisHit::Outside
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_screen_center_and_clamps_outside_drags() {
        let layout = PhoneFrameLayout::new();
        let ios = ScreenSize::new(393, 852);
        let center = layout.window_to_ios(200.0, 400.0, 400, 800, ios).unwrap();
        assert!((center.x - 196.5).abs() < 1.0);
        assert!((center.y - 426.0).abs() < 1.0);

        // Dragging above top bezel clamps to y=0 instead of returning None
        assert!(layout.window_to_ios(200.0, 2.0, 400, 800, ios).is_none());
        let clamped = layout.window_to_ios_clamped(200.0, 2.0, 400, 800, ios);
        assert_eq!(clamped.y, 0.0);
    }

    #[test]
    fn detects_hardware_buttons_close_and_bezel() {
        let layout = PhoneFrameLayout::new();
        assert_eq!(layout.hit_test(10.0, 150.0, 400, 800), ChassisHit::MuteSwitch);
        assert_eq!(layout.hit_test(10.0, 206.0, 400, 800), ChassisHit::VolumeUp);
        assert_eq!(layout.hit_test(10.0, 272.0, 400, 800), ChassisHit::VolumeDown);
        assert_eq!(layout.hit_test(390.0, 236.0, 400, 800), ChassisHit::PowerLock);
        assert_eq!(layout.hit_test(377.0, 22.0, 400, 800), ChassisHit::CloseButton);
        assert_eq!(layout.hit_test(200.0, 16.0, 400, 800), ChassisHit::BezelDrag);
        assert_eq!(layout.hit_test(2.0, 2.0, 400, 800), ChassisHit::Outside);
    }
}
