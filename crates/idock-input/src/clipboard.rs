use arboard::Clipboard;
use idock_core::{IdockError, Result};

/// Thin cross-platform wrapper around Windows/OS native clipboard.
pub struct DesktopClipboard;

impl DesktopClipboard {
    pub fn get_text() -> Result<String> {
        let mut cb =
            Clipboard::new().map_err(|e| IdockError::Input(format!("clipboard open: {e}")))?;
        cb.get_text()
            .map_err(|e| IdockError::Input(format!("clipboard read: {e}")))
    }

    pub fn set_text(text: &str) -> Result<()> {
        let mut cb =
            Clipboard::new().map_err(|e| IdockError::Input(format!("clipboard open: {e}")))?;
        cb.set_text(text.to_string())
            .map_err(|e| IdockError::Input(format!("clipboard write: {e}")))
    }
}
