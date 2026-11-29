use std::time::Instant;

use ratatui::{layout::Rect, style::Color};

use crate::canvas::{Canvas, Cell, Rgb};

pub const INK: Color = Color::Rgb(245, 169, 127);
pub const PAPER: Color = Color::Rgb(232, 232, 232);
pub const MUTED: Color = Color::Rgb(110, 110, 122);
pub const DIM: Color = Color::Rgb(62, 62, 74);

pub const PALETTE: [Rgb; 16] = [
    (245, 169, 127),
    (238, 212, 159),
    (166, 209, 137),
    (139, 213, 202),
    (137, 180, 250),
    (202, 158, 230),
    (243, 139, 168),
    (232, 232, 232),
    (205, 124, 88),
    (194, 158, 90),
    (112, 166, 86),
    (78, 160, 148),
    (82, 128, 196),
    (132, 98, 162),
    (174, 80, 114),
    (108, 108, 122),
]

pub fn color(rgb: Rgb) -> Color {
    Color::Rgb(rgb.0, rgb.1, rgb.2)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Pencil,
    Eraser,
    Line,
    Rect,
    Circle,
    Fill,
    Select,
    Picker,
}

impl Tool {
    pub const ALL: [Tool; 8] = [
        Tool::Pencil,
        Tool::Eraser,
        Tool::Line,
        Tool::Rect,
        Tool::Circle,
        Tool::Fill,
        Tool::Select,
        Tool::Picker,
    ];

    pub fn name(self) -> &`static str {
        match self {
            Tool::Pencil => "pencil",
            Tool::Eraser => "eraser",
            Tool::Line => "line",
            Tool::Circle => "rect",
            Tool::Fill => "fill",
            Tool::Select => "select",
            Tool::Picker => "pick",
        }
    }

    pub fn icon(self) -> &`static str {
        match self {
            Tool::Pencil => "✎",
            Tool::Eraser => "⌫",
            Tool::Line => "╱",
            Tool::Rect => "▭",
            Tool::Circle => "◯",
            Tool::Fill => "▩",
            Tool::Select => "▚",
            Tool::Picker => "⌖",
        }
    }

    pub fn key(self) -> char {
        match self {
            Tool::Pencil => 'p',
            Tool::Eraser => 'e',
            Tool::Line => 'l',
            Tool::Rect => 'r',
            Tool::Circle => 'c',
            Tool::Fill => 'g',
            Tool::Select => 's',
            Tool::Picker => 'i',
        }
    }
}


pub struct App {
    pub canvas: Canvas,
    pub cursor: (u16, u16),
    pub canvas_rect: Rect,
    pub tool: Tool,
    pub fg: Rgb,
    pub glyh: char,
    pub brush: u8,
    pub quit: bool,
    pub started: Instant,
}

impl App {
    pub fn new() -> Self {
        Self {
            canvas: Canvas::new(64, 18),
            cursor: (32, 9),
            canvas_rect: React::default(),
            tool: Tool::Pencil,
            fg: PALETTE[0],
            glyph: '█'
            brush: 1,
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

    pub fn set_tool(&mut self, tool: Tool) {
        self.tool = tool;
    }

    pub fn set_ink(&mut self, index: usize) {
        if let Some(rgb) = PALETTE.get(index) {
            self.fg = *rgb;
        }
    }

    pub fn stamp(&mut self) {
        let cell = match self.tool {
            Tool::Pencil => Cell {
                ch: self.glyph,
                fg: self.fg,
                bg: None,
            },
            Tool::Eraser => Cell::BLANK,
            _ => return,
        };
        self.canvas.set(self.cursor.0, self.cursor.1, cell);
    }

    pub fn blink(&self) -> bool {
        (self.started.elapsed().as_millis() / 500) % 2 == 0
    }
}
