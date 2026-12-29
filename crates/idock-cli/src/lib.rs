//! Shared iDock desktop/CLI backend library exposing `CliHubCallbacks`, hot-swap supervisor,
//! preflight planner, and file logging so both `idock` CLI and `idock-desktop` (Tauri v2)
//! execute the exact same Rust core logic with zero duplication.

pub mod gui_backend;
pub mod hotswap;
pub mod logging;
pub mod session_plan;
pub mod session_recovery;

pub use gui_backend::CliHubCallbacks;
pub use logging::{show_windows_startup_error_dialog, GuiLogMakeWriter};
