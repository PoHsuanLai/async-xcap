//! macOS backend using ScreenCaptureKit (macOS 14.0+).

use image::RgbaImage;
use screencapturekit::async_api::{AsyncSCScreenshotManager, AsyncSCShareableContent};
use screencapturekit::shareable_content::SCWindow;
use screencapturekit::stream::configuration::SCStreamConfiguration;
use screencapturekit::stream::content_filter::SCContentFilter;

use crate::error::{XCapError, XCapResult};

pub struct Window {
    sc_window: SCWindow,
}

impl Window {
    pub async fn all() -> XCapResult<Vec<Window>> {
        let content = AsyncSCShareableContent::get()
            .await
            .map_err(|e| XCapError::Sck(e.to_string()))?;

        Ok(content
            .windows()
            .into_iter()
            .map(|w| Window { sc_window: w })
            .collect())
    }

    pub fn id(&self) -> XCapResult<u32> {
        Ok(self.sc_window.window_id())
    }

    pub fn title(&self) -> XCapResult<String> {
        self.sc_window
            .title()
            .ok_or_else(|| XCapError::new("Window has no title"))
    }

    pub fn app_name(&self) -> XCapResult<String> {
        self.sc_window
            .owning_application()
            .map(|app| app.application_name())
            .ok_or_else(|| XCapError::new("Window has no owning application"))
    }

    pub fn is_on_screen(&self) -> bool {
        self.sc_window.is_on_screen()
    }

    pub async fn capture_image(&self) -> XCapResult<RgbaImage> {
        let filter = SCContentFilter::create()
            .with_window(&self.sc_window)
            .build();

        let config = SCStreamConfiguration::new();

        let cg_image = AsyncSCScreenshotManager::capture_image(&filter, &config)
            .await
            .map_err(|e| XCapError::Sck(e.to_string()))?;

        let width = cg_image.width();
        let height = cg_image.height();
        let rgba = cg_image
            .rgba_data()
            .map_err(|e| XCapError::Sck(e.to_string()))?;

        RgbaImage::from_raw(width as u32, height as u32, rgba)
            .ok_or_else(|| XCapError::new("RgbaImage::from_raw failed"))
    }
}
