//! A small truecolor type and the default drawing palette.

use ratatui::style::Color;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }

    pub fn parse(text: &str) -> Option<Self> {
        let hex = text.trim().trim_start_matches('#');
        let digits = hex
            .chars()
            .map(|c| c.to_digit(16).map(|d| d as u8))
            .collect::<Option<Vec<u8>>>()?;
        match digits[..] {
            [r, g, b] => Some(Self(r * 17, g * 17, b * 17)),
            [r1, r0, g1, g0, b1, b0] => Some(Self(r1 * 16 + r0, g1 * 16 + g0, b1 * 16 + b0)),
            _ => None,
        }
    }

    pub fn luma(self) -> f32 {
        (0.2126 * self.0 as f32 + 0.7152 * self.1 as f32 + 0.0722 * self.2 as f32) / 255.0
    }

    pub fn dim(self, factor: u8) -> Self {
        let f = |c: u8| (c as u16 * factor as u16 / 255) as u8;
        Self(f(self.0), f(self.1), f(self.2))
    }

    pub fn distance(self, other: Self) -> u32 {
        let rmean = (self.0 as i32 + other.0 as i32) / 2;
        let dr = self.0 as i32 - other.0 as i32;
        let dg = self.1 as i32 - other.1 as i32;
        let db = self.2 as i32 - other.2 as i32;
        ((((512 + rmean) * dr * dr) >> 8) + 4 * dg * dg + (((767 - rmean) * db * db) >> 8)) as u32
    }

    pub fn nearest(self, palette: &[Rgb]) -> Rgb {
        palette
            .iter()
            .copied()
            .min_by_key(|c| c.distance(self))
            .unwrap_or(self)
    }
}

impl From<Rgb> for Color {
    fn from(c: Rgb) -> Self {
        Color::Rgb(c.0, c.1, c.2)
    }
}

pub const PALETTE: [Rgb; 16] = [
    Rgb(245, 169, 127),
    Rgb(238, 212, 159),
    Rgb(166, 209, 137),
    Rgb(139, 213, 202),
    Rgb(137, 180, 250),
    Rgb(202, 158, 230),
    Rgb(243, 139, 168),
    Rgb(232, 232, 232),
    Rgb(205, 124, 88),
    Rgb(194, 158, 90),
    Rgb(112, 166, 86),
    Rgb(78, 160, 148),
    Rgb(82, 128, 196),
    Rgb(132, 98, 162),
    Rgb(174, 80, 114),
    Rgb(108, 108, 122),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_short_and_long_hex() {
        assert_eq!(Rgb::parse("#fa0"), Some(Rgb(255, 170, 0)));
        assert_eq!(Rgb::parse("89b4fa"), Some(Rgb(0x89, 0xb4, 0xfa)));
        assert_eq!(Rgb::parse("#12345"), None);
        assert_eq!(Rgb::parse("#zzz"), None);
        let c = Rgb(18, 171, 254);
        assert_eq!(Rgb::parse(&c.hex()), Some(c));
    }
}
