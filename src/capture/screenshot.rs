use anyhow::{Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use image::{DynamicImage, ImageFormat};
use screenshots::Screen;
use std::io::Cursor;

/// 截取屏幕区域，返回 base64 编码的 PNG
pub fn capture_region(x: f64, y: f64, width: f64, height: f64) -> Result<String> {
    if width <= 0.0 || height <= 0.0 {
        anyhow::bail!("region dimensions must be positive");
    }

    let screens = Screen::all().context("cannot enumerate screens")?;
    let screen = screens.into_iter().next().context("no screen found")?;

    let rgba = screen
        .capture_area(x as i32, y as i32, width as u32, height as u32)
        .context("capture_area failed")?;

    let dynamic = DynamicImage::ImageRgba8(rgba);
    let mut buf = Cursor::new(Vec::new());
    dynamic
        .write_to(&mut buf, ImageFormat::Png)
        .context("PNG encoding failed")?;

    Ok(STANDARD.encode(buf.into_inner()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_with_zero_size_returns_error() {
        let result = capture_region(0.0, 0.0, 0.0, 0.0);
        assert!(result.is_err());
    }

    #[test]
    fn region_encodes_to_base64() {
        let result = capture_region(0.0, 0.0, 10.0, 10.0);
        assert!(result.is_ok());
        let b64 = result.unwrap();
        assert!(!b64.is_empty());
        assert!(b64
            .chars()
            .all(|c| c.is_alphanumeric() || c == '+' || c == '/' || c == '='));
    }
}
