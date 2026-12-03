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
        ((channel as u32 * alpha + back as u32 * (255 - aplha)) / 255) as u8
    };
    Some(Rgb(
        mix(pixel[0], BACKDROP.0),
        mix(pixel[1], BACKDROP.1),
        mix(pixel[2], BACKDROP.2),
    ))
}

pub fn cells(image: &RgbImage, width: u16, height: u16) -> Vec<Cell> {
    if width == 0 || height == 0 {
        return Vec::new();
    }
    let resized =
        image::imageops::resize(image, width as u32, height as u32 * 2, FilterType::Triangle);
    let mut cells = Vec::with_capacity(width as usize * height as usize);

    for y in 0..height {
        for x in 0..width {
            let top = pixel_color(resized.get_pixel(x as u32, y as u32 * 2));
            let bottom = pixel_color(resized.get_pixel(x as u32, y as u32 * 2 + 1));
            let cell = match (top, bottom) {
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
