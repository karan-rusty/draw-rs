use std::collections::VecDeque;

use ratatui::style::Color;
use serde::{Deserialize, Serialize};

use crate::color::Rgb;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub ch: char,
    pub fg: Rgb,
    pub bg: Option<Rgb>,
}

impl Cell {
    pub const BLANK: Self = Self {
        ch: ' ',
        fg: Rgb(232, 232, 232),
        bg: None,
    };

    pub fn is_blank(&self) -> bool {
        self.ch == ' ' && self.bg.is_none()
    }

    pub fn fg_color(&self) -> Color {
        self.fg.into()
    }

    pub fn bg_color(&self) -> Color {
        self.bg.map_or(Color::Reset, Color::from)
    }
}

#[derive(Serialize, Deserialize)]
pub struct Canvas {
    pub width: u16,
    pub height: u16,
    cells: Vec<Cell>,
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
        (x < self.width && y < self.height).then(|| y as usize * self.width as usize + x as usize)
    }

    pub fn get(&self, x: u16, y: u16) -> Cell {
        self.index(x, y)
            .map(|i| self.cells[i])
            .unwrap_or(Cell::BLANK)
    }

    pub fn set(&mut self, x: u16, y: u16, cell: Cell) -> Option<Cell> {
        let i = self.index(x, y)?;
        Some(std::mem::replace(&mut self.cells[i], cell))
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

    pub fn is_valid(&self) -> bool {
        self.cells.len() == self.width as usize * self.height as usize
    }

    pub fn flood_region(&self, x: u16, y: u16) -> Vec<(u16, u16)> {
        let Some(start) = self.index(x, y) else {
            return Vec::new();
        };
        let target = self.cells[start];
        let mut seen = vec![false; self.cells.len()];
        let mut queue = VecDeque::from([(x, y)]);
        let mut region = Vec::new();
        seen[start] = true;

        while let Some((x, y)) = queue.pop_front() {
            region.push((x, y));
            for (nx, ny) in [
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ] {
                if let Some(i) = self.index(nx, ny)
                    && !seen[i]
                    && self.cells[i] == target
                {
                    seen[i] = true;
                    queue.push_back((nx, ny));
                }
            }
        }
        region
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall() -> Cell {
        Cell {
            ch: '#',
            fg: Rgb(255, 255, 255),
            bg: None,
        }
    }

    #[test]
    fn flood_stops_at_walls() {
        let mut canvas = Canvas::new(5, 5);
        for x in 0..5 {
            canvas.set(x, 0, wall());
            canvas.set(x, 4, wall());
        }
        for y in 0..5 {
            canvas.set(0, y, wall());
            canvas.set(4, y, wall());
        }

        let region = canvas.flood_region(2, 2);
        assert_eq!(region.len(), 9);
        assert!(region.contains(&(2, 2)));
        assert!(!region.contains(&(0, 0)));
    }

    #[test]
    fn set_and_get_address_the_same_cell() {
        let mut canvas = Canvas::new(4, 3);
        canvas.set(3, 1, wall());
        assert_eq!(canvas.get(3, 1).ch, '#');
        assert!(canvas.get(1, 3).is_blank());
        assert!(canvas.get(0, 2).is_blank());
        assert_eq!(canvas.set(4, 0, wall()), None);
    }

    #[test]
    fn resize_keeps_the_top_left() {
        let mut canvas = Canvas::new(3, 3);
        canvas.set(1, 1, wall());
        canvas.resize(5, 5);
        assert_eq!(canvas.get(1, 1).ch, '#');
        assert!(canvas.get(4, 4).is_blank());
    }
}
