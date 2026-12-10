pub mod clipboard;
pub mod mapper;
pub mod mock;
pub mod wda;

pub use clipboard::DesktopClipboard;
pub use mapper::{CoordinateMapper, ViewportRect};
pub use mock::{MockInputBackend, MockInputEvent};
pub use wda::WdaInputBackend;
