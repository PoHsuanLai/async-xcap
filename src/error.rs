use thiserror::Error;

#[derive(Error, Debug)]
pub enum XCapError {
    #[error("{0}")]
    General(String),

    #[cfg(target_os = "macos")]
    #[error("ScreenCaptureKit error: {0}")]
    Sck(String),

    #[cfg(not(target_os = "macos"))]
    #[error("xcap error: {0}")]
    Xcap(#[from] xcap::XCapError),

    #[error("image error: {0}")]
    Image(String),
}

impl XCapError {
    pub fn new(msg: impl Into<String>) -> Self {
        Self::General(msg.into())
    }
}

pub type XCapResult<T> = Result<T, XCapError>;
