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
    Home,
    AppSwitcher,
    VolumeUp,
    VolumeDown,
    Mute,
    Lock,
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

    async fn press_button(&self, button: HardwareButton) -> Result<()>;

    async fn get_clipboard(&self) -> Result<String>;

    async fn set_clipboard(&self, text: &str) -> Result<()>;
}
