//! Pictures.

use std::path::Path;

use image::imageops::{FilterType, overlay};
use image::{DynamicImage, ImageDecoder, ImageReader, Limits, Rgba, RgbaImage};

use crate::Size;

/// A picture that asks for more memory than this is damaged, or no picture
/// for a screen.
const MEMORY: u64 = 1024 * 1024 * 1024;

/// A picture in RGBA, on black and at the size of the screen. `fill`: it
/// covers all of it and loses its edges (R126).
pub fn still(file: &Path, size: Size, fill: bool) -> Result<Vec<u8>, String> {
    let read = || {
        std::panic::catch_unwind(|| read(file))
            .unwrap_or_else(|_| Err("it cannot be read".to_owned()))
    };
    let picture = read().map_err(|why| format!("{}: {why}", file.display()))?;
    let Size { width, height } = size;
    let scaled = if fill {
        picture.resize_to_fill(width, height, FilterType::Triangle)
    } else {
        picture.resize(width, height, FilterType::Triangle)
    };
    let scaled = scaled.into_rgba8();
    let mut whole = RgbaImage::from_pixel(width, height, Rgba([0, 0, 0, 255]));
    let middle = |whole: u32, own: u32| i64::from(whole.saturating_sub(own) / 2);
    let (x, y) = (
        middle(width, scaled.width()),
        middle(height, scaled.height()),
    );
    overlay(&mut whole, &scaled, x, y);
    // What is mixed may lose the last step of its opacity.
    whole.pixels_mut().for_each(|pixel| pixel.0[3] = 255);
    Ok(whole.into_raw())
}

fn read(file: &Path) -> Result<DynamicImage, String> {
    let text = |error: image::ImageError| error.to_string();
    let open = ImageReader::open(file).and_then(ImageReader::with_guessed_format);
    let mut reader = open.map_err(|error| error.to_string())?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(MEMORY);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(text)?;
    // Phones write how they were held.
    let turned = decoder.orientation().map_err(text)?;
    let mut picture = DynamicImage::from_decoder(decoder).map_err(text)?;
    picture.apply_orientation(turned);
    Ok(picture)
}
