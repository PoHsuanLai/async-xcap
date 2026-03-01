//! Windows/Linux backend wrapping xcap with an async interface.
//!
//! The async functions are thin wrappers — the actual I/O is synchronous
//! but fast on these platforms. Callers should run these in a task pool
//! if blocking is a concern.

use image::RgbaImage;

use crate::error::{XCapError, XCapResult};

pub struct Window {
    inner: xcap::Window,
}

impl Window {
    pub async fn all() -> XCapResult<Vec<Window>> {
        let windows = xcap::Window::all()?;
        Ok(windows.into_iter().map(|w| Window { inner: w }).collect())
    }

    pub fn id(&self) -> XCapResult<u32> {
        Ok(self.inner.id()?)
    }

    pub fn title(&self) -> XCapResult<String> {
        Ok(self.inner.title()?)
    }

    pub fn app_name(&self) -> XCapResult<String> {
        Ok(self.inner.app_name()?)
    }

    pub fn is_on_screen(&self) -> bool {
        !self.inner.is_minimized().unwrap_or(true)
    }

    pub async fn capture_image(&self) -> XCapResult<RgbaImage> {
        Ok(self.inner.capture_image()?)
    }
}
