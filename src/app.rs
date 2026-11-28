use std::time::Instant;

use ratatui::{layout::Rect, style::Color};

use crate::canvas::Canvas;

pub const INK: Color = Color::Rgb(245, 169, 127);
pub const PAPER: Color = Color::Rgb(232, 232, 232);
pub const MUTED: Color = Color::Rgb(110, 110, 122);
pub const DIM: Color = Color::Rgb(62, 62, 74);

pub struct App {
    pub canvas: Canvas,
    pub cursor: (u16, u16),
    pub canvas_rect: Rect,
    pub quit: bool,
    pub started: Instant,
}

impl App {
    pub fn new() -> Self {
        Self {
            canvas: Canvas::new(64, 18),
            cursor: (32, 9),
            canvas_rect: React::default(),
            quit: false,
            started: Instant::now(),
        }
    }

    pub fn set_canvas_size(&mut self, width: u16, height: u16) {
        self.canvas.resize(width, height);
        self.cursor.0 = self.cursor.0.min(width.saturating_sub(1));
        self.cursor.1 = self.cursor.1.min(height.saturating_sub(1));
    }

    pub fn move_cursor(&mut self, dx: i32, dy: i32) {
        let x = (self.cursor.0 as i32 + dx).clamp(0, self.canvas.width.saturating_sub(1) as i32);
        let y = (self.cursor.1 as i32 + dy).clamp(0, self.canvas.height.saturating_sub(1) as i32);
        self.cursor = (x as u16, y as u16);
    }

    pub fn blink(&self) -> bool {
        (self.started.elapsed().as_millis() / 500) % 2 == 0
    }
}
