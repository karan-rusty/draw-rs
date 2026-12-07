use std::env;
use std::io::{self, stdout};

use base64::Engine;
use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyEventKind, MouseEventKind},
    execute,
    style::Print,
    terminal::{Clear, ClearType},
};
use image::{ImageEncoder, RgbaImage};
use ratatui::DefaultTerminal;

/// Cell size in pixels assumed when the terminal doesn't report one.
const FALLBACK_CELL: (u32, u32) = (8, 16);

pub fn available() -> bool {
    env::var_os("KITTY_WINDOW_ID").is_some()
        || env::var("TERM")
            .map(|term| term.contains("kitty"))
            .unwrap_or(false)
        || env::var("TERM_PROGRAM")
            .map(|program| matches!(program.as_str(), "kitty" | "ghostty" | "WezTerm"))
            .unwrap_or(false)
}

pub fn png(image: &RgbaImage) -> Vec<u8> {
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            image::ExtendedColorType::Rgba8,
        )
        .expect("png encoding cannot fail on a Vec");
    bytes
}

pub fn transmit(png: &[u8], cols: u16, rows: u16) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(png);
    let chunks = encoded.as_bytes().chunks(4096);
    let total = chunks.len();
    let mut out = String::with_capacity(encoded.len() + total * 32);

    for (i, chunk) in chunks.enumerate() {
        let more = u8::from(i + 1 < total);
        let payload = std::str::from_utf8(chunk).expect("base64 is ascii");
        if i == 0 {
            out.push_str(&format!(
                "\x1b_Ga=T,f=100,q=2,c={cols},r={rows},m={more};{payload}\x1b\\"
            ));
        } else {
            out.push_str(&format!("\x1b_Gm={more};{payload}\x1b\\"));
        }
    }
    out
}

pub fn clear() -> &'static str {
    "\x1b_Ga=d,d=A,q=2\x1b\\"
}

/// Largest cell box inside `area` that keeps the image's aspect ratio.
pub fn fit(image: (u32, u32), area: (u16, u16), cell: (u32, u32)) -> (u16, u16) {
    let (iw, ih) = (image.0.max(1) as f64, image.1.max(1) as f64);
    let (cols, rows) = (area.0.max(1) as f64, area.1.max(1) as f64);
    let (cw, ch) = (cell.0.max(1) as f64, cell.1.max(1) as f64);

    let cols_for_rows = rows * ch * iw / (ih * cw);
    if cols_for_rows <= cols {
        ((cols_for_rows.round() as u16).max(1), area.1.max(1))
    } else {
        let rows_for_cols = cols * cw * ih / (iw * ch);
        (area.0.max(1), (rows_for_cols.round() as u16).max(1))
    }
}

fn cell_size(cols: u16, rows: u16) -> (u32, u32) {
    match crossterm::terminal::window_size() {
        Ok(size) if size.width > 0 && size.height > 0 && cols > 0 && rows > 0 => (
            size.width as u32 / cols as u32,
            size.height as u32 / rows as u32,
        ),
        _ => FALLBACK_CELL,
    }
}

pub fn show(terminal: &mut DefaultTerminal, image: &RgbaImage) -> io::Result<()> {
    let (cols, rows) = crossterm::terminal::size()?;
    let area = (cols, rows.saturating_sub(1));
    let (c, r) = fit(image.dimensions(), area, cell_size(cols, rows));
    let escape = transmit(&png(image), c, r);
    let mut out = stdout();
    execute!(
        out,
        Clear(ClearType::All),
        MoveTo(area.0.saturating_sub(c) / 2, area.1.saturating_sub(r) / 2),
        Print(escape),
        MoveTo(0, area.1),
        Print("  any key closes the image  ")
    )?;

    loop {
        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => break,
            Event::Mouse(mouse) if matches!(mouse.kind, MouseEventKind::Down(_)) => break,
            _ => {}
        }
    }

    execute!(out, Print(clear()), Clear(ClearType::All))?;
    terminal.clear()
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn png_has_the_png_signature() {
        let image = RgbaImage::from_pixel(2, 2, Rgba([10, 20, 30, 255]));
        let bytes = png(&image);
        assert_eq!(&bytes[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    }

    #[test]
    fn large_images_are_chunked() {
        let escape = transmit(&[0u8; 9000], 80, 24);
        assert!(escape.starts_with("\x1b_Ga=T,f=100,q=2,c=80,r=24,m=1;"));
        assert!(escape.ends_with("\x1b\\"));
        assert!(escape.contains("\x1b_Gm=1;"));
        assert!(escape.contains("\x1b_Gm=0;"));
        assert_eq!(escape.matches("\x1b_G").count(), 3);
    }

    #[test]
    fn fit_keeps_the_aspect_ratio() {
        // A square image on 8x16 cells needs twice as many columns as rows.
        assert_eq!(fit((100, 100), (80, 24), (8, 16)), (48, 24));
        // A very wide image is limited by the columns instead.
        assert_eq!(fit((1000, 100), (80, 24), (8, 16)), (80, 4));
    }
}
