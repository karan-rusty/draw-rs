use image::{RgbaImage, imageops::FilterType};

use crate::canvas::Cell;
use crate::color::Rgb;

const BACKDROP: Rgb = Rgb(18, 18, 22);

fn pixel_color(pixel: &image::Rgba<u8>) -> Option<Rgb> {
    let alpha = pixel[3] as u32;
    if alpha < 16 {
        return None;
    }
    let mix = |channel: u8, back: u8| {
        ((channel as u32 * alpha + back as u32 * (255 - alpha)) / 255) as u8
    };
    Some(Rgb(
        mix(pixel[0], BACKDROP.0),
        mix(pixel[1], BACKDROP.1),
        mix(pixel[2], BACKDROP.2),
    ))
}

/// Renders `image` as half-block cells covering a `width`×`height` canvas.
/// Each cell holds two roughly square pixels stacked vertically; the image is
/// scaled to fit and centred so its proportions survive.
pub fn cells(image: &RgbaImage, width: u16, height: u16) -> Vec<Cell> {
    let (cols, rows) = (width as u32, height as u32 * 2);
    let (iw, ih) = image.dimensions();
    if cols == 0 || rows == 0 || iw == 0 || ih == 0 {
        return Vec::new();
    }
    let scale = (cols as f64 / iw as f64).min(rows as f64 / ih as f64);
    let w = ((iw as f64 * scale).round() as u32).clamp(1, cols);
    let h = ((ih as f64 * scale).round() as u32).clamp(1, rows);
    let (ox, oy) = ((cols - w) / 2, (rows - h) / 2);
    let resized = image::imageops::resize(image, w, h, FilterType::Triangle);
    let pixel = |x: u32, y: u32| {
        let (x, y) = (x.checked_sub(ox)?, y.checked_sub(oy)?);
        (x < w && y < h).then(|| pixel_color(resized.get_pixel(x, y)))?
    };

    let mut cells = Vec::with_capacity(width as usize * height as usize);
    for y in 0..height as u32 {
        for x in 0..cols {
            let cell = match (pixel(x, y * 2), pixel(x, y * 2 + 1)) {
                (None, None) => Cell::BLANK,
                (Some(fg), None) => Cell {
                    ch: '▀',
                    fg,
                    bg: None,
                },
                (None, Some(fg)) => Cell {
                    ch: '▄',
                    fg,
                    bg: None,
                },
                (Some(fg), Some(bg)) => Cell {
                    ch: '▀',
                    fg,
                    bg: Some(bg),
                },
            };
            cells.push(cell);
        }
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn wide_image_is_letterboxed() {
        // 20x10 pixels into a 10x10 canvas (10x20 pixels): 10x5 pixels, rows 7..12.
        let image = RgbaImage::from_pixel(20, 10, Rgba([200, 0, 0, 255]));
        let cells = cells(&image, 10, 10);
        assert_eq!(cells.len(), 100);
        assert!(cells[..30].iter().all(Cell::is_blank));
        assert!(cells[40..50].iter().all(|c| c.ch == '▀' && c.bg.is_some()));
        assert!(cells[70..].iter().all(Cell::is_blank));
    }
}
