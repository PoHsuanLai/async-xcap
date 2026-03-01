//! Async cross-platform window capture.
//!
//! Provides an async API for enumerating windows and capturing screenshots.
//! On macOS, uses ScreenCaptureKit for truly non-blocking capture.
//! On Windows/Linux, wraps xcap with an async interface.

mod error;

#[cfg(target_os = "macos")]
mod sck;
#[cfg(not(target_os = "macos"))]
mod xcap_backend;

pub use error::{XCapError, XCapResult};

#[cfg(target_os = "macos")]
pub use sck::Window;
#[cfg(not(target_os = "macos"))]
pub use xcap_backend::Window;
