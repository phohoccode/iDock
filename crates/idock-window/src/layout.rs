use idock_core::{DevicePlatform, Point, ResolvedLanguage, ScreenSize, TouchCoordinateSpace};

/// Display orientation of the floating iPhone Pro chassis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneOrientation {
    /// Upright portrait (earpiece at top, Volume/Mute on left, Power on right).
    Portrait,
    /// Rotated 90° counter-clockwise (earpiece/Dynamic Island on left, Volume/Mute on bottom, Power on top).
    LandscapeLeft,
    /// Rotated 90° clockwise (earpiece/Dynamic Island on right, Volume/Mute on top, Power on bottom).
    LandscapeRight,
}

impl PhoneOrientation {
    pub fn is_landscape(self) -> bool {
        matches!(self, Self::LandscapeLeft | Self::LandscapeRight)
    }

    /// Shader numeric encoding (`0.0 = Portrait`, `1.0 = LandscapeLeft`, `2.0 = LandscapeRight`).
    pub fn as_shader_f32(self) -> f32 {
        match self {
            Self::Portrait => 0.0,
            Self::LandscapeLeft => 1.0,
            Self::LandscapeRight => 2.0,
        }
    }

    /// Cycles Portrait -> LandscapeLeft -> LandscapeRight -> Portrait.
    pub fn next_manual(self) -> Self {
        match self {
            Self::Portrait => Self::LandscapeLeft,
            Self::LandscapeLeft => Self::LandscapeRight,
            Self::LandscapeRight => Self::Portrait,
        }
    }

    pub fn label(self, lang: ResolvedLanguage) -> &'static str {
        match (self, lang) {
            (Self::Portrait, ResolvedLanguage::Vi) => "Dọc",
            (Self::Portrait, ResolvedLanguage::En) => "Portrait",
            (Self::LandscapeLeft, ResolvedLanguage::Vi) => "Ngang (Trái)",
            (Self::LandscapeLeft, ResolvedLanguage::En) => "Landscape (Left)",
            (Self::LandscapeRight, ResolvedLanguage::Vi) => "Ngang (Phải)",
            (Self::LandscapeRight, ResolvedLanguage::En) => "Landscape (Right)",
        }
    }

    pub fn label_vi(self) -> &'static str {
        self.label(ResolvedLanguage::Vi)
    }
}

/// Shared normalized `[0..1]` canonical portrait layout geometry for the floating iPhone Pro chassis.
/// Used identically by both the WGSL SDF shader (`gpu.rs`) and mouse hit-testing (`lib.rs`).
#[derive(Debug, Clone, Copy)]
pub struct PhoneFrameLayout {
    /// Outer metallic chassis bounds in canonical portrait UV `[0..1]`.
    pub body_x0: f32,
    pub body_x1: f32,
    pub body_y0: f32,
    pub body_y1: f32,
    /// Inner OLED screen bounds in canonical portrait UV `[0..1]`.
    pub screen_x0: f32,
    pub screen_x1: f32,
    pub screen_y0: f32,
    pub screen_y1: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChassisHit {
    /// Inside the active OLED screen — maps to exact iOS logical coordinates.
    Screen(u32, u32),
    /// Mute / Action hardware switch.
    MuteSwitch,
    /// Volume Up hardware button.
    VolumeUp,
    /// Volume Down hardware button.
    VolumeDown,
    /// Power / Lock hardware button.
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

    /// Ideal portrait desktop window aspect ratio (`width / height`, ~`0.482`).
    pub fn ideal_portrait_aspect(ios_portrait_w: u32, ios_portrait_h: u32) -> f64 {
        let short = ios_portrait_w.min(ios_portrait_h).max(1) as f64;
        let long = ios_portrait_w.max(ios_portrait_h).max(1) as f64;
        let screen_aspect = short / long;
        let l = Self::new();
        let sw = (l.screen_x1 - l.screen_x0) as f64;
        let sh = (l.screen_y1 - l.screen_y0) as f64;
        screen_aspect * (sh / sw)
    }

    /// Ideal desktop window `(width, height)` for a given physical phone length (`long_edge_px`)
    /// and orientation — rotating keeps the exact same 1:1 physical phone size!
    pub fn window_size_for_orientation(
        ios_portrait_size: ScreenSize,
        long_edge_px: f64,
        orientation: PhoneOrientation,
    ) -> (f64, f64) {
        let portrait_aspect =
            Self::ideal_portrait_aspect(ios_portrait_size.width, ios_portrait_size.height);
        let short_edge_px = (long_edge_px * portrait_aspect).round();
        if orientation.is_landscape() {
            (long_edge_px.round(), short_edge_px)
        } else {
            (short_edge_px, long_edge_px.round())
        }
    }

    /// Transforms window UV `(u, v)` into canonical portrait chassis UV `(pu, pv)`.
    #[inline]
    pub fn to_portrait_uv(u: f32, v: f32, orientation: PhoneOrientation) -> (f32, f32) {
        match orientation {
            PhoneOrientation::Portrait => (u, v),
            PhoneOrientation::LandscapeLeft => (1.0 - v, u),
            PhoneOrientation::LandscapeRight => (v, 1.0 - u),
        }
    }

    /// Maps window pixel `(wx, wy)` inside `(win_w, win_h)` to exact iOS portrait hardware
    /// logical coordinates (matching `UniversalHidServiceClient`'s fixed physical sensor axes).
    #[allow(dead_code)]
    pub fn window_to_ios(
        &self,
        wx: f64,
        wy: f64,
        win_w: u32,
        win_h: u32,
        ios_size: ScreenSize,
        orientation: PhoneOrientation,
    ) -> Option<Point> {
        let u = (wx / win_w.max(1) as f64) as f32;
        let v = (wy / win_h.max(1) as f64) as f32;
        let (pu, pv) = Self::to_portrait_uv(u, v, orientation);
        if pu < self.screen_x0 || pu > self.screen_x1 || pv < self.screen_y0 || pv > self.screen_y1
        {
            return None;
        }
        Some(self.window_to_ios_clamped(wx, wy, win_w, win_h, ios_size, orientation))
    }

    /// Maps window pixel `(wx, wy)` to iOS logical coordinates, clamping to screen edges
    /// so live drags that travel past the bezel finish smoothly at the edge instead of snapping back.
    #[allow(dead_code)]
    pub fn window_to_ios_clamped(
        &self,
        wx: f64,
        wy: f64,
        win_w: u32,
        win_h: u32,
        ios_size: ScreenSize,
        orientation: PhoneOrientation,
    ) -> Point {
        let u = (wx / win_w.max(1) as f64) as f32;
        let v = (wy / win_h.max(1) as f64) as f32;
        let (pu, pv) = Self::to_portrait_uv(u, v, orientation);
        let sx = ((pu - self.screen_x0) / (self.screen_x1 - self.screen_x0)).clamp(0.0, 1.0) as f64;
        let sy = ((pv - self.screen_y0) / (self.screen_y1 - self.screen_y0)).clamp(0.0, 1.0) as f64;
        let short_w = ios_size.width.min(ios_size.height) as f64;
        let long_h = ios_size.width.max(ios_size.height) as f64;
        Point::new(sx * short_w, sy * long_h)
    }

    /// Maps window pixel `(wx, wy)` inside `(win_w, win_h)` to exact device coordinates according
    /// to `touch_space`:
    /// - `FixedPortraitSensor` (iOS CoreDevice HID): fixed physical portrait digitizer axes.
    /// - `OrientedScreen` (Android scrcpy): upright screen coordinates matching the current
    ///   rendered video dimensions `(video_size.width, video_size.height)` so rotation never skews touch.
    #[allow(clippy::too_many_arguments)]
    pub fn window_to_device(
        &self,
        wx: f64,
        wy: f64,
        win_w: u32,
        win_h: u32,
        logical_size: ScreenSize,
        video_size: ScreenSize,
        orientation: PhoneOrientation,
        touch_space: TouchCoordinateSpace,
    ) -> Option<Point> {
        let u = (wx / win_w.max(1) as f64) as f32;
        let v = (wy / win_h.max(1) as f64) as f32;
        let (pu, pv) = Self::to_portrait_uv(u, v, orientation);
        if pu < self.screen_x0 || pu > self.screen_x1 || pv < self.screen_y0 || pv > self.screen_y1
        {
            return None;
        }
        Some(self.window_to_device_clamped(
            wx,
            wy,
            win_w,
            win_h,
            logical_size,
            video_size,
            orientation,
            touch_space,
        ))
    }

    /// Maps window pixel `(wx, wy)` to device coordinates, clamping to screen edges.
    #[allow(clippy::too_many_arguments)]
    pub fn window_to_device_clamped(
        &self,
        wx: f64,
        wy: f64,
        win_w: u32,
        win_h: u32,
        logical_size: ScreenSize,
        video_size: ScreenSize,
        orientation: PhoneOrientation,
        touch_space: TouchCoordinateSpace,
    ) -> Point {
        let u = (wx / win_w.max(1) as f64) as f32;
        let v = (wy / win_h.max(1) as f64) as f32;
        let (pu, pv) = Self::to_portrait_uv(u, v, orientation);
        let sx = ((pu - self.screen_x0) / (self.screen_x1 - self.screen_x0)).clamp(0.0, 1.0) as f64;
        let sy = ((pv - self.screen_y0) / (self.screen_y1 - self.screen_y0)).clamp(0.0, 1.0) as f64;

        match touch_space {
            TouchCoordinateSpace::FixedPortraitSensor => {
                let short_w = logical_size.width.min(logical_size.height) as f64;
                let long_h = logical_size.width.max(logical_size.height) as f64;
                Point::new(sx * short_w, sy * long_h)
            }
            TouchCoordinateSpace::OrientedScreen => {
                let target_w = video_size.width.max(1) as f64;
                let target_h = video_size.height.max(1) as f64;
                // Match `chassis.wgsl` tex_uv transform so touch hits the exact rendered pixel!
                let (tx, ty) = match orientation {
                    PhoneOrientation::Portrait => (sx, sy),
                    PhoneOrientation::LandscapeLeft => (sy, 1.0 - sx),
                    PhoneOrientation::LandscapeRight => (1.0 - sy, sx),
                };
                Point::new(tx * target_w, ty * target_h)
            }
        }
    }

    /// Classifies a click at window pixel `(wx, wy)` into OLED Screen, Side Hardware Buttons,
    /// Close Button (always at window top-right), Bezel Drag, or Outside.
    /// On Android, the iOS-only physical Mute Switch zone is treated as `BezelDrag`.
    pub fn hit_test_for_platform(
        &self,
        wx: f64,
        wy: f64,
        win_w: u32,
        win_h: u32,
        orientation: PhoneOrientation,
        platform: DevicePlatform,
    ) -> ChassisHit {
        let hit = self.hit_test(wx, wy, win_w, win_h, orientation);
        if platform == DevicePlatform::Android && hit == ChassisHit::MuteSwitch {
            ChassisHit::BezelDrag
        } else {
            hit
        }
    }

    /// Classifies a click at window pixel `(wx, wy)` into OLED Screen, Side Hardware Buttons,
    /// Close Button (always at window top-right), Bezel Drag, or Outside.
    pub fn hit_test(
        &self,
        wx: f64,
        wy: f64,
        win_w: u32,
        win_h: u32,
        orientation: PhoneOrientation,
    ) -> ChassisHit {
        let u = (wx / win_w.max(1) as f64) as f32;
        let v = (wy / win_h.max(1) as f64) as f32;

        // Close button always stays intuitively at window top-right corner
        let (close_cx, close_cy, close_rad, aspect_ref) = if orientation.is_landscape() {
            let inv_aspect = win_h.max(1) as f32 / win_w.max(1) as f32;
            (0.972_f32, 0.058_f32, 0.022_f32, inv_aspect)
        } else {
            let aspect = win_w.max(1) as f32 / win_h.max(1) as f32;
            (0.942_f32, 0.028_f32, 0.022_f32, aspect)
        };
        let (dx_c, dy_c) = if orientation.is_landscape() {
            (u - close_cx, (v - close_cy) * aspect_ref)
        } else {
            ((u - close_cx) * aspect_ref, v - close_cy)
        };
        if (dx_c * dx_c + dy_c * dy_c).sqrt() <= close_rad {
            return ChassisHit::CloseButton;
        }

        // Transform to canonical portrait UV so all 4 buttons, OLED screen, and bezel rotate identically!
        let (pu, pv) = Self::to_portrait_uv(u, v, orientation);

        // Left side hardware buttons (Mute/Action, Volume Up, Volume Down)
        if pu >= 0.002 && pu <= self.body_x0 + 0.014 {
            if (0.168..=0.208).contains(&pv) {
                return ChassisHit::MuteSwitch;
            }
            if (0.220..=0.295).contains(&pv) {
                return ChassisHit::VolumeUp;
            }
            if (0.304..=0.378).contains(&pv) {
                return ChassisHit::VolumeDown;
            }
        }

        // Right side Power / Lock button
        if pu >= self.body_x1 - 0.014 && pu <= 0.998 && (0.242..=0.352).contains(&pv) {
            return ChassisHit::PowerLock;
        }

        // Active OLED screen
        if pu >= self.screen_x0
            && pu <= self.screen_x1
            && pv >= self.screen_y0
            && pv <= self.screen_y1
        {
            return ChassisHit::Screen(wx as u32, wy as u32);
        }

        // Outer metallic body / black bezel
        if pu >= self.body_x0 && pu <= self.body_x1 && pv >= self.body_y0 && pv <= self.body_y1 {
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
        let center = layout
            .window_to_ios(200.0, 400.0, 400, 800, ios, PhoneOrientation::Portrait)
            .unwrap();
        assert!((center.x - 196.5).abs() < 1.0);
        assert!((center.y - 426.0).abs() < 1.0);

        assert!(layout
            .window_to_ios(200.0, 2.0, 400, 800, ios, PhoneOrientation::Portrait)
            .is_none());
        let clamped =
            layout.window_to_ios_clamped(200.0, 2.0, 400, 800, ios, PhoneOrientation::Portrait);
        assert_eq!(clamped.y, 0.0);
    }

    #[test]
    fn detects_hardware_buttons_close_and_bezel() {
        let layout = PhoneFrameLayout::new();
        assert_eq!(
            layout.hit_test(10.0, 150.0, 400, 800, PhoneOrientation::Portrait),
            ChassisHit::MuteSwitch
        );
        assert_eq!(
            layout.hit_test(10.0, 206.0, 400, 800, PhoneOrientation::Portrait),
            ChassisHit::VolumeUp
        );
        assert_eq!(
            layout.hit_test(10.0, 272.0, 400, 800, PhoneOrientation::Portrait),
            ChassisHit::VolumeDown
        );
        assert_eq!(
            layout.hit_test(390.0, 236.0, 400, 800, PhoneOrientation::Portrait),
            ChassisHit::PowerLock
        );
        assert_eq!(
            layout.hit_test(377.0, 22.0, 400, 800, PhoneOrientation::Portrait),
            ChassisHit::CloseButton
        );
        assert_eq!(
            layout.hit_test(200.0, 16.0, 400, 800, PhoneOrientation::Portrait),
            ChassisHit::BezelDrag
        );
        assert_eq!(
            layout.hit_test(2.0, 2.0, 400, 800, PhoneOrientation::Portrait),
            ChassisHit::Outside
        );
    }

    #[test]
    fn rotates_buttons_and_touch_coords_in_landscape() {
        let layout = PhoneFrameLayout::new();
        let ios = ScreenSize::new(393, 852);

        // LandscapeLeft (800x400): Power button moves to TOP edge around x=236 (pv=0.295, pu=0.975)
        assert_eq!(
            layout.hit_test(236.0, 10.0, 800, 400, PhoneOrientation::LandscapeLeft),
            ChassisHit::PowerLock
        );
        // VolumeUp moves to BOTTOM edge around x=206 (pv=0.258, pu=0.025)
        assert_eq!(
            layout.hit_test(206.0, 390.0, 800, 400, PhoneOrientation::LandscapeLeft),
            ChassisHit::VolumeUp
        );
        // Center of landscape screen maps to center of portrait hardware digitizer
        let center = layout
            .window_to_ios(400.0, 200.0, 800, 400, ios, PhoneOrientation::LandscapeLeft)
            .unwrap();
        assert!((center.x - 196.5).abs() < 1.0);
        assert!((center.y - 426.0).abs() < 1.0);
    }

    #[test]
    fn maps_android_oriented_screen_coordinates_accurately_across_rotations() {
        let layout = PhoneFrameLayout::new();
        let portrait_vid = ScreenSize::new(1080, 2400);
        let land_vid = ScreenSize::new(2400, 1080);

        // Portrait top-left near screen origin
        let tl_p = layout
            .window_to_device(
                40.0,
                40.0,
                400,
                800,
                portrait_vid,
                portrait_vid,
                PhoneOrientation::Portrait,
                TouchCoordinateSpace::OrientedScreen,
            )
            .unwrap();
        assert!(tl_p.x < 150.0 && tl_p.y < 150.0);

        // LandscapeLeft (800x400): top-left of window (60, 40) must map to top-left of 2400x1080 video!
        let tl_l = layout
            .window_to_device(
                60.0,
                40.0,
                800,
                400,
                portrait_vid,
                land_vid,
                PhoneOrientation::LandscapeLeft,
                TouchCoordinateSpace::OrientedScreen,
            )
            .unwrap();
        assert!(
            tl_l.x < 300.0 && tl_l.y < 200.0,
            "LandscapeLeft top-left should stay near (0,0), got ({:.1}, {:.1})",
            tl_l.x,
            tl_l.y
        );

        // LandscapeLeft bottom-right of window (740, 360) must map near (2400, 1080)!
        let br_l = layout
            .window_to_device(
                740.0,
                360.0,
                800,
                400,
                portrait_vid,
                land_vid,
                PhoneOrientation::LandscapeLeft,
                TouchCoordinateSpace::OrientedScreen,
            )
            .unwrap();
        assert!(
            br_l.x > 2000.0 && br_l.y > 850.0,
            "LandscapeLeft bottom-right should stay near (2400,1080), got ({:.1}, {:.1})",
            br_l.x,
            br_l.y
        );

        // Android hides iOS MuteSwitch hit target
        assert_eq!(
            layout.hit_test_for_platform(
                10.0,
                150.0,
                400,
                800,
                PhoneOrientation::Portrait,
                DevicePlatform::Android
            ),
            ChassisHit::BezelDrag
        );
    }
}
