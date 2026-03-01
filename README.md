# async-xcap

[![CI](https://github.com/PoHsuanLai/async-xcap/actions/workflows/ci.yml/badge.svg)](https://github.com/PoHsuanLai/async-xcap/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/async-xcap.svg)](https://crates.io/crates/async-xcap)
[![Documentation](https://docs.rs/async-xcap/badge.svg)](https://docs.rs/async-xcap)
[![License](https://img.shields.io/crates/l/async-xcap.svg)](LICENSE-MIT)

Async cross-platform window capture for Rust.

- **macOS**: Truly async via [ScreenCaptureKit](https://developer.apple.com/documentation/screencapturekit) (requires macOS 14.0+)
- **Windows/Linux**: Async wrapper around [xcap](https://crates.io/crates/xcap)

## Usage

```toml
[dependencies]
async-xcap = "0.1"
```

```rust
use async_xcap::Window;

let windows = Window::all().await?;

for window in &windows {
    println!("{}: {}", window.id()?, window.title()?);
}

// Capture a window
let image = windows[0].capture_image().await?;
image.save("screenshot.png")?;
```

## API

```rust
impl Window {
    pub async fn all() -> XCapResult<Vec<Window>>;
    pub fn id(&self) -> XCapResult<u32>;
    pub fn title(&self) -> XCapResult<String>;
    pub fn app_name(&self) -> XCapResult<String>;
    pub fn is_on_screen(&self) -> bool;
    pub async fn capture_image(&self) -> XCapResult<RgbaImage>;
}
```

## Platform Details

| Platform | Backend | Async |
|----------|---------|-------|
| macOS 14+ | ScreenCaptureKit | Native async |
| Windows | xcap (Win32 API) | Sync behind async fn |
| Linux | xcap (X11/XCB) | Sync behind async fn |

On macOS, `capture_image()` is truly non-blocking — it uses Apple's ScreenCaptureKit async API. On Windows and Linux, the underlying capture calls are synchronous. The async signature allows callers to run captures in a task pool without API changes.

## macOS Permissions

On macOS, screen capture requires the **Screen Recording** permission. The OS will prompt the user on first capture. You can check permission status programmatically via the ScreenCaptureKit API.

## License

Licensed under either of

- [Apache License, Version 2.0](LICENSE-APACHE)
- [MIT License](LICENSE-MIT)

at your option.
