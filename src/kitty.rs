use std::env;

use base64::Engine;
use image::{ImageEncoder, RgbaImage};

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
