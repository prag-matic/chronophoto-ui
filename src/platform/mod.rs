//! Cross-platform Windows 11 DWM Mica backdrop support, preference listener,
//! and multi-window theme/backdrop synchronization.
//!
//! All `windows-sys` and `raw-window-handle` calls are gated behind
//! `#[cfg(all(target_os = "windows", feature = "mica"))]`. Non-Windows targets
//! and `--no-default-features` Windows builds expose identical public signatures
//! as safe opaque stubs.

pub mod coordinator;
pub mod high_contrast;
pub mod probe;

#[cfg(not(all(target_os = "windows", feature = "mica")))]
mod stub;
#[cfg(all(target_os = "windows", feature = "mica"))]
mod win32;

#[cfg(not(all(target_os = "windows", feature = "mica")))]
use stub as imp;
#[cfg(all(target_os = "windows", feature = "mica"))]
use win32 as imp;

pub use coordinator::*;
pub use high_contrast::*;
pub use probe::*;

/// Returns the raw platform Win32 `HWND` (`isize`) for `window`, if available.
pub fn window_hwnd_raw(window: &gpui_kit::Window) -> Option<isize> {
    imp::win32_hwnd(window).map(|h| h as isize)
}
