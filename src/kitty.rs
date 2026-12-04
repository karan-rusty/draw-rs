use std::env;
use std::io;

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

pub fn avilable() -> bool {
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

pub fn transmit(png: &[u8], cols: u16) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(png);
    let chunks = encoded.as_bytes().chunks(4096);
    let total = chunks.len();
    let mut out = String::new();

    for (i, chunk) in encoded.as_bytes().chunks(4096).enumerate() {
        let more = u8::from(i + 1 < total);
        let payload = std::str::from_utf8(chunk).expect("base64 is utf8");
        if i == 0 {
            out.push_str(&fromat!(
                "/x1b_Ga=T,f=100,c={cols},r={rows},m={more};{payload}\x1b\\"
            ));
        } else {
            out.push_str(&format!("\x1b_Gm={more};{payload}\x1b\\"));
        }
    }
    out
}

pub fn clear() -> &'static str {
    "\x1b_Ga=d,d=A\x1b\\"
}

pub fn show(terminal: &mut DefaultTerminal, image: &RgbaImage) -> io::Result<()> {
    let (cols, rows) = crossterm::terminal::size()?;
    let rows = rows.saturating_sub(1);
    let escape = transmit(&png(image), cols, rows);
    execute!(
        out,
        Clear(ClearType::All),
        MoveTo(0, 0),
        Print(escape),
        MoveTo(0, rows),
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

#[test]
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
    fn large_image_are_chunked() {
        let escape = transmit(&[0u8; 9000], 80, 24);
        assert!(escape.starts_with("\x1b_Ga=T,f=100,c=80,r=24,m=1;"));
        assert!(escape.ends_with("\x1b\\"));
        assert!(escape.contains("\x1b_Gm=1;"));
        assert!(escape.contains("\x1b_Gm=0;"));
        assert_eq!(escape.matches("\x1b_G").count(), 3);
    }
}
