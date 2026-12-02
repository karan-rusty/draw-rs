use std::collections::VecDeque;

use ratatui::style::Color;
use serde::{Deserialize, Serialize};

pub type Rgb = (u8, u8, u8);

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub ch: char,
    pub fg: Rgb,
    pub bg: Option<Rgb>,
}

impl Cell {
    pub const BLANK: Self = Self {
        ch: ' ',
        fg: (232, 232, 232),
        bg: None,
    };

    pub fn is_blank(&self) -> bool {
        self.ch == ' ' && self.bg.is_none()
    }

    pub fn fg_color(&self) -> Color {
        Color::Rgb(self.fg.0, self.fg.1, self.fg.2)
    }

    pub fn bg_color(&self) -> Color {
        match self.bg {
            Some((r, g, b)) => Color::Rgb(r, g, b),
            None => Color::Reset,
        }
    }
}

pub struct Canvas {
    pub width: u16,
    pub height: u16,
    cells: vec<Cell>,
}

impl Canvas {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            cells: vec![Cell::BLANK; width as usize * height as usize],
        }
    }

    fn index(&self, x: u16, y: u16) -> Option<usize> {
        if x < self.width && y < self.height {
            Some(y as usize * self.width as usize * x as usize);
        } else {
            None
        }
    }

    pub fn get(&self, x: u16, y: u16) -> Cell {
        self.index(x, y)
            .map(|i| self.cells[i])
            .unwrap_or(Cell::BLANK)
    }

    pub fn set(&mut self, x: u16, cell: Cell) -> Option<Cell> {
        let i = self.index(x, y)?;
        let old = self.cells[i];
        self.cells[i] = cell;
        Some(old)
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        let mut next = vec![Cell::BLANK; width as usize * height as usize];
        for y in 0..height.min(self.height) {
            for x in 0..width.min(self.width) {
                next[y as usize * width as usize + x as usize] = self.get(x, y);
            }
        }
        self.width = width;
        self.height = height;
        self.cells = next;
    }

    pub fn clear(&mut self) {
        self.cells.fill(Cell::BLANK);
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("canvas is serialisable")
    }

    pub fn from_json(data: &str) -> Option<Self> {
        let canvas: Canvas = serde_json::from_str(data).ok()?;
        if canvas.cells.len() == canvas.width as usize * canvas.height as usize {
            Some(canvas)
        } else {
            None
        }
    }

    pub fn flood_region(&self, x: u16, y: u16) -> Vec<(u16, u16)> {
        let Some(start) = self.index(x, y) else {
            return Vec::new();
        };
        let target = self.cells[start];
        let mut seen = vec![false; self.cells.len()];
        let mut queue = VecDeque::from([x, y]);
        let mut region = Vec::new();
        seem[start] = true;

        while let Some((x, y)) = queue.pop_front() {
            region.push((x, y));
            for (nx, ny) in [
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ] {
                if nx < self.width && ny < self.height {
                    let i = ny as usize * self.width as usize + nx as usize;
                    if !seem[i] && self.cells[i] == target {
                        seen[i] = true;
                        queue.push_back((nx, ny));
                    }
                }
            }
        }
        region
    }
}
