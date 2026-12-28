use crate::config::VietnameseInputMode;
use crate::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenSize {
    pub width: u32,
    pub height: u32,
}

impl ScreenSize {
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HardwareButton {
    Back,
    Home,
    AppSwitcher,
    VolumeUp,
    VolumeDown,
    Mute,
    Lock,
    ToggleDisplayPower,
}

/// Coordinate space expected by an `InputBackend` for touch injection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TouchCoordinateSpace {
    /// iOS CoreDevice HID: fixed physical portrait digitizer coordinates regardless of rotation.
    #[default]
    FixedPortraitSensor,
    /// Android scrcpy: coordinates match the currently rendered upright video dimensions `(w, h)`.
    OrientedScreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyAction {
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Delete,
    Tab,
    SelectAll,
    Copy,
    Paste,
    Cut,
    Undo,
    Redo,
}

/// Pluggable iOS input control backend (e.g., WebDriverAgent/XCUITest or future HID bridge).
#[async_trait]
pub trait InputBackend: Send + Sync {
    fn backend_name(&self) -> &'static str;

    async fn connect(&self) -> Result<()>;

    async fn health_check(&self) -> Result<bool>;

    async fn screen_size(&self) -> Result<ScreenSize>;

    async fn tap(&self, point: Point) -> Result<()>;

    async fn drag(&self, from: Point, to: Point, duration_ms: u64) -> Result<()>;

    /// Returns true if this backend supports low-latency real-time touch streaming
    /// (`touch_down` / `touch_move` / `touch_up`) directly as the mouse moves.
    fn supports_live_touch(&self) -> bool {
        false
    }

    /// Returns true if this backend supports real iOS pasteboard synchronization (`get_clipboard` / `set_clipboard`).
    fn supports_clipboard(&self) -> bool {
        false
    }

    /// Returns true if this backend supports full Unicode / IME text entry (vs ASCII-only HID keycodes).
    fn supports_unicode_text(&self) -> bool {
        false
    }

    /// Returns the active Vietnamese input transcoding mode for HID text entry.
    fn vietnamese_input_mode(&self) -> VietnameseInputMode {
        VietnameseInputMode::Vni
    }

    /// Returns the coordinate space used by touch coordinates (`FixedPortraitSensor` for iOS,
    /// `OrientedScreen` for Android scrcpy).
    fn touch_coordinate_space(&self) -> TouchCoordinateSpace {
        TouchCoordinateSpace::FixedPortraitSensor
    }

    /// Updates the backend's knowledge of the currently rendered video frame dimensions
    /// atomically (used by `OrientedScreen` backends like Android scrcpy to avoid rotation races).
    fn update_video_dimensions(&self, _size: ScreenSize) {}

    /// Returns true if this backend supports native scroll wheel injection (`scroll`).
    fn supports_native_scroll(&self) -> bool {
        false
    }

    /// Sends a native scroll event at `center` (Android `SC_CONTROL_MSG_TYPE_INJECT_SCROLL_EVENT`).
    async fn scroll(&self, _center: Point, _h_scroll: f32, _v_scroll: f32) -> Result<()> {
        Ok(())
    }

    /// Turns the physical device display on or off while keeping mirroring active (Android).
    async fn set_display_power(&self, _on: bool) -> Result<()> {
        Ok(())
    }

    /// Updates the Vietnamese input transcoding mode live during an active session.
    fn set_vietnamese_input_mode(&self, _mode: VietnameseInputMode) {}

    async fn touch_down(&self, _point: Point) -> Result<()> {
        Ok(())
    }

    async fn touch_move(&self, _point: Point) -> Result<()> {
        Ok(())
    }

    async fn touch_up(&self, _point: Point) -> Result<()> {
        Ok(())
    }

    async fn pinch(&self, center: Point, scale: f64, velocity: f64) -> Result<()>;

    async fn type_text(&self, text: &str) -> Result<()>;

    /// Sends a hardware keyboard navigation key or editing shortcut (arrows, Delete, Tab,
    /// `Cmd+A/C/V/X/Z/Shift+Z`). Returns `Ok(true)` if handled natively by the backend,
    /// or `Ok(false)` if unsupported so callers may fall back.
    async fn send_key_action(&self, _action: KeyAction) -> Result<bool> {
        Ok(false)
    }

    async fn press_button(&self, button: HardwareButton) -> Result<()>;

    async fn get_clipboard(&self) -> Result<String>;

    async fn set_clipboard(&self, text: &str) -> Result<()>;
}
