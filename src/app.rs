use std::path::PathBuf;
use std::time::{Duration, Instant};

use crossterm::event::MouseButton;
use image::RgbaImage;
use ratatui::layout::Rect;

use crate::canvas::{Canvas, Cell};
use crate::color::{PALETTE, Rgb};
use crate::geom;
use crate::kitty;
use crate::underlay;

pub const GLYPHS: [char; 16] = [
    '█', '▓', '▒', '░', '●', '○', '◆', '◇', '▲', '△', '✚', '✱', '@', '#', '%', '*',
];

const MAX_UNDO: usize = 128;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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

    pub fn name(self) -> &'static str {
        match self {
            Tool::Pencil => "pencil",
            Tool::Eraser => "eraser",
            Tool::Line => "line",
            Tool::Rect => "rect",
            Tool::Circle => "circle",
            Tool::Fill => "fill",
            Tool::Select => "select",
            Tool::Picker => "pick",
        }
    }

    pub fn icon(self) -> &'static str {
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

#[derive(serde::Serialize)]
struct SketchFile<'a> {
    canvas: &'a Canvas,
    image: Option<String>,
}

#[derive(serde::Deserialize)]
struct SavedSketch {
    canvas: Canvas,
    #[serde(default)]
    image: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum LoadedSketch {
    Wrapped(SavedSketch),
    Plain(Canvas),
}

/// One cell edit. Positions rather than flat indices, so history survives the
/// canvas growing with the terminal.
#[derive(Clone)]
struct Change {
    x: u16,
    y: u16,
    before: Cell,
    after: Cell,
}

struct Patch {
    changes: Vec<Change>,
}

#[derive(Clone)]
pub struct Clip {
    pub width: u16,
    pub height: u16,
    pub cells: Vec<Cell>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Drag {
    Freehand,
    Erase,
    Shape,
    Select,
}

pub struct App {
    pub canvas: Canvas,
    pub cursor: (u16, u16),
    pub canvas_rect: Rect,
    pub tool: Tool,
    pub fg: Rgb,
    pub glyph: char,
    pub brush: u8,
    pub fill_shapes: bool,
    pub anchor: Option<(u16, u16)>,
    pub preview: Vec<(u16, u16, Cell)>,
    pub selection: Option<(u16, u16, u16, u16)>,
    pub pasting: bool,
    pub quit: bool,
    pub started: Instant,
    pub tool_hits: Vec<(Rect, Tool)>,
    pub swatch_hits: Vec<(Rect, Rgb)>,
    pub glyph_hits: Vec<(Rect, char)>,
    pub brush_hits: Vec<(Rect, u8)>,
    pub underlay: Vec<Cell>,
    pub underlay_visible: bool,
    pub image: Option<RgbaImage>,
    pub image_path: Option<PathBuf>,
    pub preview_requested: bool,
    pub show_help: bool,
    view: (u16, u16),
    clipboard: Option<Clip>,
    file: PathBuf,
    message: Option<(String, Instant)>,
    input: Option<String>,
    undo: Vec<Patch>,
    redo: Vec<Patch>,
    changes: Option<Vec<Change>>,
    drag: Option<Drag>,
    last: Option<(u16, u16)>,
}

impl App {
    pub fn new() -> Self {
        Self {
            canvas: Canvas::new(0, 0),
            cursor: (0, 0),
            canvas_rect: Rect::default(),
            tool: Tool::Pencil,
            fg: PALETTE[0],
            glyph: GLYPHS[0],
            brush: 1,
            fill_shapes: false,
            anchor: None,
            preview: Vec::new(),
            selection: None,
            pasting: false,
            quit: false,
            started: Instant::now(),
            tool_hits: Vec::new(),
            swatch_hits: Vec::new(),
            glyph_hits: Vec::new(),
            brush_hits: Vec::new(),
            underlay: Vec::new(),
            underlay_visible: false,
            image: None,
            image_path: None,
            preview_requested: false,
            show_help: false,
            view: (0, 0),
            clipboard: None,
            file: PathBuf::from("sketch.json"),
            message: None,
            input: None,
            undo: Vec::new(),
            redo: Vec::new(),
            changes: None,
            drag: None,
            last: None,
        }
    }

    /// Records the visible canvas area. The canvas grows to cover it but never
    /// shrinks, so making the terminal smaller hides cells instead of erasing them.
    pub fn set_view(&mut self, width: u16, height: u16) {
        let first = self.view == (0, 0);
        self.view = (width, height);
        if width > self.canvas.width || height > self.canvas.height {
            self.canvas
                .resize(width.max(self.canvas.width), height.max(self.canvas.height));
            self.rebuild_underlay();
        }
        if first {
            self.cursor = (width / 2, height / 2);
        }
        let (w, h) = self.bounds();
        let clamped = (
            self.cursor.0.min(w.saturating_sub(1)),
            self.cursor.1.min(h.saturating_sub(1)),
        );
        if clamped != self.cursor {
            self.cursor = clamped;
            self.refresh_preview();
        }
    }

    /// The part of the canvas that is on screen.
    fn bounds(&self) -> (u16, u16) {
        (
            self.view.0.min(self.canvas.width),
            self.view.1.min(self.canvas.height),
        )
    }

    pub fn clear_hits(&mut self) {
        self.tool_hits.clear();
        self.swatch_hits.clear();
        self.glyph_hits.clear();
        self.brush_hits.clear();
    }

    pub fn move_cursor(&mut self, dx: i32, dy: i32) {
        let (w, h) = self.bounds();
        let x = (self.cursor.0 as i32 + dx).clamp(0, w.saturating_sub(1) as i32);
        let y = (self.cursor.1 as i32 + dy).clamp(0, h.saturating_sub(1) as i32);
        self.cursor = (x as u16, y as u16);
        self.refresh_preview();
    }

    pub fn set_tool(&mut self, tool: Tool) {
        self.tool = tool;
        self.pasting = false;
        self.anchor = None;
        self.drag = None;
        self.preview.clear();
    }

    pub fn set_ink(&mut self, index: usize) {
        if let Some(rgb) = PALETTE.get(index) {
            self.fg = *rgb;
            self.refresh_preview();
        }
    }

    pub fn set_glyph(&mut self, glyph: char) {
        self.glyph = glyph;
        self.refresh_preview();
    }

    pub fn set_brush(&mut self, brush: u8) {
        self.brush = brush.clamp(1, 8);
    }

    pub fn cycle_glyph(&mut self, dir: i32) {
        let i = GLYPHS.iter().position(|g| *g == self.glyph).unwrap_or(0) as i32;
        let n = GLYPHS.len() as i32;
        self.set_glyph(GLYPHS[(i + dir).rem_euclid(n) as usize]);
    }

    pub fn adjust_brush(&mut self, dir: i32) {
        self.set_brush((self.brush as i32 + dir).clamp(1, 8) as u8);
    }

    pub fn toggle_fill(&mut self) {
        self.fill_shapes = !self.fill_shapes;
        self.refresh_preview();
        self.notify(if self.fill_shapes {
            "solid shapes"
        } else {
            "outline shapes"
        });
    }

    pub fn load_image(&mut self, path: &str) {
        match self.set_image(path) {
            Ok(()) => self.notify(format!("tracing {path}")),
            Err(err) => self.notify(format!("image failed: {err}")),
        }
    }

    fn set_image(&mut self, path: &str) -> Result<(), String> {
        let opened = image::open(path).map_err(|err| err.to_string())?;
        self.image = Some(opened.to_rgba8());
        self.image_path = Some(PathBuf::from(path));
        self.underlay_visible = true;
        self.rebuild_underlay();
        Ok(())
    }

    fn drop_image(&mut self) {
        self.image = None;
        self.image_path = None;
        self.underlay.clear();
        self.underlay_visible = false;
    }

    pub fn toggle_underlay(&mut self) {
        if self.image.is_none() {
            self.notify("no image loaded · :image <path>");
            return;
        }
        self.underlay_visible = !self.underlay_visible;
        self.notify(if self.underlay_visible {
            "image underlay on"
        } else {
            "image underlay off"
        });
    }

    fn rebuild_underlay(&mut self) {
        self.underlay = match &self.image {
            Some(image) => underlay::cells(image, self.canvas.width, self.canvas.height),
            None => Vec::new(),
        };
    }

    pub fn request_preview(&mut self) {
        if self.image.is_none() {
            self.notify("no image loaded · :image <path>");
            return;
        }
        if !kitty::available() {
            self.notify("kitty graphics not detected");
            return;
        }
        self.preview_requested = true;
    }

    pub fn help_open(&self) -> bool {
        self.show_help
    }

    pub fn toggle_help(&mut self) {
        self.show_help = !self.show_help;
    }

    pub fn close_help(&mut self) {
        self.show_help = false;
    }

    pub fn notify(&mut self, text: impl Into<String>) {
        self.message = Some((text.into(), Instant::now()));
    }

    pub fn message(&self) -> Option<&str> {
        self.message
            .as_ref()
            .filter(|(_, at)| at.elapsed() < Duration::from_secs(3))
            .map(|(text, _)| text.as_str())
    }

    pub fn open_command(&mut self) {
        self.input = Some(String::new());
    }

    pub fn command(&self) -> Option<&str> {
        self.input.as_deref()
    }

    pub fn type_char(&mut self, c: char) {
        if let Some(input) = &mut self.input {
            input.push(c);
        }
    }

    pub fn backspace(&mut self) {
        if let Some(input) = &mut self.input {
            input.pop();
        }
    }

    pub fn close_command(&mut self) {
        self.input = None;
    }

    pub fn run_command(&mut self) {
        let Some(line) = self.input.take() else {
            return;
        };
        let line = line.trim();
        let (command, arg) = line
            .split_once(char::is_whitespace)
            .map_or((line, ""), |(command, arg)| (command, arg.trim()));
        match command {
            "" => {}
            "save" | "w" => {
                if !arg.is_empty() {
                    self.file = PathBuf::from(arg);
                }
                self.save();
            }
            "open" | "e" => {
                if !arg.is_empty() {
                    self.file = PathBuf::from(arg);
                }
                self.load();
            }
            "clear" => self.clear_canvas(),
            "view" => self.request_preview(),
            "image" | "img" => match arg {
                "" => self.notify("usage: :image <path> · :image off"),
                "off" => {
                    self.drop_image();
                    self.notify("image removed");
                }
                path => self.load_image(path),
            },
            "color" | "ink" => match Rgb::parse(arg) {
                Some(rgb) => {
                    self.fg = rgb;
                    self.refresh_preview();
                    self.notify(format!("ink {}", rgb.hex()));
                }
                None => self.notify("usage: :color #rrggbb"),
            },
            "help" => self.toggle_help(),
            "q" | "quit" => self.quit = true,
            _ => self.notify(format!("unknown command: {command}")),
        }
    }

    fn begin_edit(&mut self) {
        self.changes = Some(Vec::new());
    }

    fn end_edit(&mut self) {
        let Some(changes) = self.changes.take() else {
            return;
        };
        if changes.is_empty() {
            return;
        }
        self.undo.push(Patch { changes });
        if self.undo.len() > MAX_UNDO {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    fn put(&mut self, x: u16, y: u16, cell: Cell) {
        let Some(before) = self.canvas.set(x, y, cell) else {
            return;
        };
        if before != cell
            && let Some(changes) = &mut self.changes
        {
            changes.push(Change {
                x,
                y,
                before,
                after: cell,
            });
        }
    }

    fn apply(&mut self, patch: &Patch, forward: bool) {
        if forward {
            for change in &patch.changes {
                self.canvas.set(change.x, change.y, change.after);
            }
        } else {
            for change in patch.changes.iter().rev() {
                self.canvas.set(change.x, change.y, change.before);
            }
        }
    }

    pub fn undo(&mut self) {
        if let Some(patch) = self.undo.pop() {
            self.cancel();
            self.apply(&patch, false);
            self.redo.push(patch);
        } else {
            self.notify("nothing to undo");
        }
    }

    pub fn redo(&mut self) {
        if let Some(patch) = self.redo.pop() {
            self.cancel();
            self.apply(&patch, true);
            self.undo.push(patch);
        } else {
            self.notify("nothing to redo");
        }
    }

    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    fn paint_at(&mut self, x: u16, y: u16, cell: Cell) {
        let b = self.brush as i32;
        let start = -((b - 1) / 2);
        for dy in start..start + b {
            for dx in start..start + b {
                let px = x as i32 + dx;
                let py = y as i32 + dy;
                if px >= 0 && py >= 0 && px <= u16::MAX as i32 && py <= u16::MAX as i32 {
                    self.put(px as u16, py as u16, cell);
                }
            }
        }
    }

    fn ink_cell(&self) -> Cell {
        Cell {
            ch: self.glyph,
            fg: self.fg,
            bg: None,
        }
    }

    fn selection_bounds(&self) -> Option<(u16, u16, u16, u16)> {
        self.selection
            .map(|(x0, y0, x1, y1)| (x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)))
    }

    pub fn copy(&mut self) {
        let Some((x0, y0, x1, y1)) = self.selection_bounds() else {
            self.notify("nothing selected");
            return;
        };
        let width = x1 - x0 + 1;
        let height = y1 - y0 + 1;
        let mut cells = Vec::with_capacity(width as usize * height as usize);
        for y in y0..=y1 {
            for x in x0..=x1 {
                cells.push(self.canvas.get(x, y));
            }
        }
        self.clipboard = Some(Clip {
            width,
            height,
            cells,
        });
        self.notify(format!("copied {width}x{height}"));
    }

    pub fn cut(&mut self) {
        let Some(bounds) = self.selection_bounds() else {
            self.notify("nothing selected");
            return;
        };
        self.copy();
        self.clear_region(bounds);
        self.notify(format!(
            "cut {}x{}",
            bounds.2 - bounds.0 + 1,
            bounds.3 - bounds.1 + 1
        ));
    }

    pub fn delete_selection(&mut self) {
        if let Some(bounds) = self.selection_bounds() {
            self.clear_region(bounds);
        }
    }

    fn clear_region(&mut self, (x0, y0, x1, y1): (u16, u16, u16, u16)) {
        self.begin_edit();
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.put(x, y, Cell::BLANK);
            }
        }
        self.end_edit();
    }

    pub fn select_all(&mut self) {
        let (w, h) = self.bounds();
        if w == 0 || h == 0 {
            return;
        }
        self.tool = Tool::Select;
        self.selection = Some((0, 0, w - 1, h - 1));
        self.anchor = None;
        self.pasting = false;
        self.preview.clear();
    }

    pub fn save(&mut self) {
        let image = self
            .image_path
            .as_ref()
            .map(|path| path.display().to_string());
        let sketch = SketchFile {
            canvas: &self.canvas,
            image,
        };
        let path = self.file.display().to_string();
        let result = serde_json::to_string(&sketch)
            .map_err(|err| err.to_string())
            .and_then(|json| std::fs::write(&self.file, json).map_err(|err| err.to_string()));
        match result {
            Ok(()) => self.notify(format!("saved {path}")),
            Err(err) => self.notify(format!("save failed: {err}")),
        }
    }

    pub fn load(&mut self) {
        let path = self.file.display().to_string();
        let data = match std::fs::read_to_string(&self.file) {
            Ok(data) => data,
            Err(err) => {
                self.notify(format!("open failed: {err}"));
                return;
            }
        };
        let (canvas, image) = match serde_json::from_str::<LoadedSketch>(&data) {
            Ok(LoadedSketch::Wrapped(sketch)) => (sketch.canvas, sketch.image),
            Ok(LoadedSketch::Plain(canvas)) => (canvas, None),
            Err(_) => {
                self.notify(format!("{path} is not a smudge sketch"));
                return;
            }
        };
        if !canvas.is_valid() {
            self.notify(format!("{path} is not a smudge sketch"));
            return;
        }

        self.canvas = canvas;
        self.undo.clear();
        self.redo.clear();
        self.cancel();
        self.drop_image();
        // Grow back to at least the visible area.
        let (w, h) = self.view;
        self.set_view(w, h);

        let note = match image {
            Some(image) if self.set_image(&image).is_ok() => {
                format!("opened {path} · tracing {image}")
            }
            Some(_) => format!("opened {path} · image missing"),
            None => format!("opened {path}"),
        };
        self.notify(note);
    }

    pub fn clear_canvas(&mut self) {
        self.begin_edit();
        for y in 0..self.canvas.height {
            for x in 0..self.canvas.width {
                self.put(x, y, Cell::BLANK);
            }
        }
        self.end_edit();
        self.notify("canvas cleared · ^z brings it back");
    }

    pub fn start_paste(&mut self) {
        if self.clipboard.is_some() {
            self.pasting = true;
            self.anchor = None;
            self.drag = None;
            self.preview.clear();
            self.notify("move with arrows or mouse · space or click stamps");
        } else {
            self.notify("clipboard is empty");
        }
    }

    fn commit_paste(&mut self) {
        let Some(clip) = self.clipboard.take() else {
            self.pasting = false;
            return;
        };
        let (cx, cy) = self.cursor;
        let (w, h) = self.bounds();
        self.begin_edit();
        for y in 0..clip.height.min(h.saturating_sub(cy)) {
            for x in 0..clip.width.min(w.saturating_sub(cx)) {
                let cell = clip.cells[y as usize * clip.width as usize + x as usize];
                self.put(cx + x, cy + y, cell);
            }
        }
        self.end_edit();
        self.selection = Some((
            cx,
            cy,
            cx.saturating_add(clip.width - 1).min(w.saturating_sub(1)),
            cy.saturating_add(clip.height - 1).min(h.saturating_sub(1)),
        ));
        self.pasting = false;
        self.notify(format!("stamped {}x{}", clip.width, clip.height));
        self.clipboard = Some(clip);
    }

    pub fn press(&mut self) {
        if self.pasting {
            self.commit_paste();
            return;
        }
        let (x, y) = self.cursor;
        match self.tool {
            Tool::Pencil | Tool::Eraser => {
                let cell = if self.tool == Tool::Eraser {
                    Cell::BLANK
                } else {
                    self.ink_cell()
                };
                self.begin_edit();
                self.paint_at(x, y, cell);
                self.end_edit();
            }
            Tool::Line | Tool::Rect | Tool::Circle => {
                if self.anchor.is_some() {
                    self.commit_shape();
                } else {
                    self.anchor = Some(self.cursor);
                    self.refresh_preview();
                }
            }
            Tool::Fill => {
                let region = self.canvas.flood_region(x, y);
                let cell = self.ink_cell();
                self.begin_edit();
                for (x, y) in region {
                    self.put(x, y, cell);
                }
                self.end_edit();
            }
            Tool::Picker => {
                let cell = self.canvas.get(x, y);
                if cell.is_blank() {
                    self.notify("nothing to pick here");
                } else {
                    self.fg = cell.fg;
                    if cell.ch != ' ' {
                        self.glyph = cell.ch;
                    }
                    self.set_tool(Tool::Pencil);
                    self.notify(format!("picked {} {}", self.glyph, self.fg.hex()));
                }
            }
            Tool::Select => {
                if self.anchor.is_some() {
                    self.finish_selection();
                } else {
                    self.anchor = Some(self.cursor);
                    self.selection = Some((x, y, x, y));
                }
            }
        }
    }

    fn finish_selection(&mut self) {
        let Some(anchor) = self.anchor.take() else {
            return;
        };
        self.selection = Some((anchor.0, anchor.1, self.cursor.0, self.cursor.1));
        if let Some((x0, y0, x1, y1)) = self.selection_bounds() {
            self.notify(format!(
                "selection {}x{} · ^c copy · ^x cut · del clears",
                x1 - x0 + 1,
                y1 - y0 + 1
            ));
        }
    }

    pub fn cancel(&mut self) {
        if self.changes.is_some() {
            self.end_edit();
        }
        self.anchor = None;
        self.preview.clear();
        self.selection = None;
        self.pasting = false;
        self.drag = None;
        self.last = None;
    }

    fn refresh_preview(&mut self) {
        self.preview.clear();
        let Some(anchor) = self.anchor else {
            return;
        };

        if self.tool == Tool::Select {
            self.selection = Some((anchor.0, anchor.1, self.cursor.0, self.cursor.1));
            return;
        }

        let a = (anchor.0 as i32, anchor.1 as i32);
        let b = (self.cursor.0 as i32, self.cursor.1 as i32);
        let points = match self.tool {
            Tool::Line => geom::line(a, b),
            Tool::Rect => geom::rect(a, b, self.fill_shapes),
            Tool::Circle => {
                let (dx, dy) = ((b.0 - a.0) as f64, (b.1 - a.1) as f64);
                geom::circle(a, dx.hypot(dy).round() as i32, self.fill_shapes)
            }
            _ => Vec::new(),
        };
        let cell = self.ink_cell();
        for (x, y) in points {
            if x >= 0 && y >= 0 && x < self.canvas.width as i32 && y < self.canvas.height as i32 {
                self.preview.push((x as u16, y as u16, cell));
            }
        }
    }

    fn commit_shape(&mut self) {
        self.anchor = None;
        let preview = std::mem::take(&mut self.preview);
        self.begin_edit();
        for (x, y, cell) in preview {
            self.put(x, y, cell);
        }
        self.end_edit();
    }

    pub fn clipboard(&self) -> Option<&Clip> {
        self.clipboard.as_ref()
    }

    /// Canvas cell under a screen position, if it is on the visible canvas.
    pub fn canvas_pos(&self, col: u16, row: u16) -> Option<(u16, u16)> {
        let rect = self.canvas_rect;
        let (w, h) = self.bounds();
        let x = col.checked_sub(rect.x)?;
        let y = row.checked_sub(rect.y)?;
        (x < w.min(rect.width) && y < h.min(rect.height)).then_some((x, y))
    }

    /// Like `canvas_pos`, but pins positions outside the canvas to its edge so
    /// drags that leave the canvas keep tracking.
    fn clamped_pos(&self, col: u16, row: u16) -> Option<(u16, u16)> {
        let rect = self.canvas_rect;
        let (w, h) = self.bounds();
        let (w, h) = (w.min(rect.width), h.min(rect.height));
        if w == 0 || h == 0 {
            return None;
        }
        Some((
            col.saturating_sub(rect.x).min(w - 1),
            row.saturating_sub(rect.y).min(h - 1),
        ))
    }

    fn click_ui(&mut self, col: u16, row: u16) -> bool {
        let inside = |rect: &Rect| {
            col >= rect.x
                && col < rect.x + rect.width
                && row >= rect.y
                && row < rect.y + rect.height
        };
        if let Some(&(_, tool)) = self.tool_hits.iter().find(|(rect, _)| inside(rect)) {
            self.set_tool(tool);
            return true;
        }
        if let Some(&(_, rgb)) = self.swatch_hits.iter().find(|(rect, _)| inside(rect)) {
            self.fg = rgb;
            self.refresh_preview();
            return true;
        }
        if let Some(&(_, glyph)) = self.glyph_hits.iter().find(|(rect, _)| inside(rect)) {
            self.set_glyph(glyph);
            return true;
        }
        if let Some(&(_, brush)) = self.brush_hits.iter().find(|(rect, _)| inside(rect)) {
            self.set_brush(brush);
            return true;
        }
        false
    }

    pub fn mouse_down(&mut self, col: u16, row: u16, button: MouseButton) {
        if button == MouseButton::Left && self.click_ui(col, row) {
            return;
        }
        let Some((x, y)) = self.canvas_pos(col, row) else {
            return;
        };
        self.cursor = (x, y);

        if button == MouseButton::Right {
            if self.pasting || self.anchor.is_some() {
                self.cancel();
                return;
            }
            self.begin_edit();
            self.paint_at(x, y, Cell::BLANK);
            self.drag = Some(Drag::Erase);
            self.last = Some((x, y));
            return;
        }

        if self.pasting {
            self.commit_paste();
            return;
        }

        match self.tool {
            Tool::Pencil | Tool::Eraser => {
                let cell = if self.tool == Tool::Eraser {
                    Cell::BLANK
                } else {
                    self.ink_cell()
                };
                self.begin_edit();
                self.paint_at(x, y, cell);
                self.drag = Some(Drag::Freehand);
                self.last = Some((x, y));
            }
            Tool::Line | Tool::Rect | Tool::Circle => {
                if self.anchor.is_some() {
                    // Second click of a click-move-click shape.
                    self.refresh_preview();
                    self.commit_shape();
                } else {
                    self.anchor = Some((x, y));
                    self.refresh_preview();
                    self.drag = Some(Drag::Shape);
                }
            }
            Tool::Fill | Tool::Picker => self.press(),
            Tool::Select => {
                if self.anchor.is_some() {
                    self.finish_selection();
                } else {
                    self.anchor = Some((x, y));
                    self.selection = Some((x, y, x, y));
                    self.drag = Some(Drag::Select);
                }
            }
        }
    }

    pub fn mouse_drag(&mut self, col: u16, row: u16) {
        let Some(drag) = self.drag else {
            return;
        };
        let Some((x, y)) = self.clamped_pos(col, row) else {
            return;
        };
        match drag {
            Drag::Freehand | Drag::Erase => {
                let cell = if drag == Drag::Erase || self.tool == Tool::Eraser {
                    Cell::BLANK
                } else {
                    self.ink_cell()
                };
                let (lx, ly) = self.last.unwrap_or((x, y));
                for (px, py) in geom::line((lx as i32, ly as i32), (x as i32, y as i32)) {
                    self.paint_at(px as u16, py as u16, cell);
                }
                self.last = Some((x, y));
                self.cursor = (x, y);
            }
            Drag::Shape | Drag::Select => {
                self.cursor = (x, y);
                self.refresh_preview();
            }
        }
    }

    /// Pointer movement with no button held: the cursor follows the mouse, so
    /// pending shapes, selections and pastes track it.
    pub fn mouse_move(&mut self, col: u16, row: u16) {
        if self.drag.is_some() {
            return;
        }
        if let Some(pos) = self.canvas_pos(col, row)
            && pos != self.cursor
        {
            self.cursor = pos;
            self.refresh_preview();
        }
    }

    pub fn mouse_up(&mut self) {
        match self.drag.take() {
            Some(Drag::Freehand | Drag::Erase) => self.end_edit(),
            // A click without a drag leaves the shape open; the next click finishes it.
            Some(Drag::Shape) if self.anchor != Some(self.cursor) => self.commit_shape(),
            Some(Drag::Select) if self.anchor == Some(self.cursor) => {
                self.anchor = None;
                self.selection = None;
            }
            Some(Drag::Select) => self.finish_selection(),
            Some(Drag::Shape) | None => {}
        }
        self.last = None;
    }

    pub fn scroll(&mut self, up: bool) {
        self.cycle_glyph(if up { -1 } else { 1 });
    }

    pub fn blink(&self) -> bool {
        (self.started.elapsed().as_millis() / 500).is_multiple_of(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(width: u16, height: u16) -> App {
        let mut app = App::new();
        app.canvas_rect = Rect::new(0, 0, width, height);
        app.set_view(width, height);
        app
    }

    #[test]
    fn undo_and_redo_a_stamp() {
        let mut app = app(10, 6);
        app.cursor = (2, 2);
        app.press();
        assert!(!app.canvas.get(2, 2).is_blank());
        app.undo();
        assert!(app.canvas.get(2, 2).is_blank());
        app.redo();
        assert!(!app.canvas.get(2, 2).is_blank());
    }

    #[test]
    fn copy_and_paste_a_selection() {
        let mut app = app(12, 6);
        app.cursor = (1, 1);
        app.press();
        app.selection = Some((1, 1, 1, 1));
        app.copy();
        app.cursor = (5, 3);
        app.start_paste();
        app.press();
        assert!(!app.canvas.get(5, 3).is_blank());
        assert!(app.clipboard().is_some());
    }

    #[test]
    fn brush_paints_a_square() {
        let mut app = app(10, 10);
        app.brush = 3;
        app.cursor = (5, 5);
        app.press();
        for y in 4..=6 {
            for x in 4..=6 {
                assert!(!app.canvas.get(x, y).is_blank(), "{x},{y}");
            }
        }
        assert!(app.canvas.get(3, 5).is_blank());
        assert!(app.canvas.get(7, 5).is_blank());
    }

    #[test]
    fn shrinking_the_view_keeps_the_drawing() {
        let mut app = app(20, 10);
        app.cursor = (15, 8);
        app.press();
        app.set_view(10, 5);
        assert_eq!(app.cursor, (9, 4));
        app.set_view(20, 10);
        assert!(!app.canvas.get(15, 8).is_blank());
        app.undo();
        assert!(app.canvas.get(15, 8).is_blank());
    }

    #[test]
    fn line_drag_commits_on_release() {
        let mut app = app(10, 10);
        app.set_tool(Tool::Line);
        app.mouse_down(1, 1, MouseButton::Left);
        app.mouse_drag(5, 1);
        app.mouse_up();
        assert!((1..=5).all(|x| !app.canvas.get(x, 1).is_blank()));
        assert!(app.anchor.is_none());
        assert_eq!(app.undo_len(), 1);
    }

    #[test]
    fn freehand_drag_is_one_undo_step_and_fills_gaps() {
        let mut app = app(10, 10);
        app.mouse_down(0, 0, MouseButton::Left);
        app.mouse_drag(6, 0);
        app.mouse_up();
        assert!((0..=6).all(|x| !app.canvas.get(x, 0).is_blank()));
        assert_eq!(app.undo_len(), 1);
        app.undo();
        assert!((0..=6).all(|x| app.canvas.get(x, 0).is_blank()));
    }

    #[test]
    fn circle_tool_previews_a_circle() {
        let mut app = app(20, 20);
        app.set_tool(Tool::Circle);
        app.cursor = (10, 10);
        app.press();
        app.move_cursor(3, 0);
        assert!(app.preview.iter().any(|&(x, y, _)| (x, y) == (13, 10)));
        assert!(app.preview.iter().any(|&(x, y, _)| (x, y) == (10, 7)));
    }

    #[test]
    fn save_then_open_round_trips() {
        let path = std::env::temp_dir().join(format!("smudge-test-{}.json", std::process::id()));
        let mut app = app(8, 4);
        app.cursor = (3, 2);
        app.press();
        app.run_command_line(&format!("save {}", path.display()));

        let mut other = self::app(8, 4);
        other.run_command_line(&format!("open {}", path.display()));
        std::fs::remove_file(&path).unwrap();
        assert_eq!(other.canvas.get(3, 2), app.canvas.get(3, 2));
        assert!(!other.canvas.get(3, 2).is_blank());
    }

    impl App {
        fn run_command_line(&mut self, line: &str) {
            self.input = Some(line.to_string());
            self.run_command();
        }
    }
}
