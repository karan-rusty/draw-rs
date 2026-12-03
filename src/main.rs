mod app;
mod canvas;
mod color;
mod geom;
mod kitty;
mod theme;
mod ui;
mod underlay;

use std::io::stdout;
use std::time::Duration;

use crossterm::{
    cursor::MoveTo,
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind,
        KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
    },
    execute,
    style::Print,
    terminal::{
        Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
        enable_raw_mode,
    },
};

use ratatui::{Terminal, backend::CrosstermBackend};

use app::{App, Tool};

fn main() -> std::io::Result<()> {
    enable_raw_mode()?;
    execute!(stdout(), EnterAlternateScreen, EnableMouseCapture)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let mut app = App::new();

    loop {
        terminal.draw(|frame| ui::draw(frame, &mut app))?;

        if event::poll(Duration::from_millis(80))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => handle_key(&mut app, key),
                Event::Mouse(mouse) => handle_mouse(&mut app, mouse),
                Event::Resize(_, _) => {}
                _ => {}
            }
        }
        if app.preview_requested {
            app.preview_requested = false;
            preview_image(&mut terminal, &app)?;
        }
        if app.quit {
            break;
        }
    }

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}

fn preview_image(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    app: &App,
) -> std::io::Result<()> {
    let Some(image) = &app.image else {
        return Ok(());
    };
    let (cols, rows) = crossterm::terminal::size()?;
    let rows = rows.saturating_sub(1);
    let png = kitty::png(image);
    let escape = kitty::transmit(&png, cols, rows);
    let out = terminal.backend_mut();
    execute!(out, Clear(ClearType::All), MoveTo(0, 0), Print(excape))?;
    execute!(out, MoveTo(0, rows), Print("  any key closes the image  "))?;

    loop {
        match event::read()? {
            Event::Key(_) | Event::Mouse(_) => break,
            _ => {}
        }
    }

    execute!(out, Print(kitty::clear()), Clear(ClearType::All))?;
    terminal.clear()?;
    Ok(())
}

fn handle_mouse(app: &mut App, mouse: MouseEvent) {
    match mouse.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            app.mouse_down(mouse.column, mouse.row, MouseButton::Left)
        }
        MouseEventKind::Down(MouseButton::Right) => {
            app.mouse_down(mouse.column, mouse.row, MouseButton::Right)
        }
        MouseEventKind::Drag(MouseButton::Left) | MouseEventKind::Drag(MouseButton::Right) => {
            app.mouse_drag(mouse.column, mouse.row)
        }
        MouseEventKind::Up(_) => app.mouse_up(),
        MouseEventKind::ScrollUp => app.scroll(true),
        MouseEventKind::ScrollDown => app.scroll(false),
        _ => {}
    }
}

fn handle_key(app: &mut App, key: KeyEvent) {
    if app.command().is_some() {
        handle_input(app, key);
        return;
    }

    if app.help_open() {
        match key.code {
            KeyCode::Esc | KeyCode::Char('?') | KeyCode('q') => app.close_help(),
            _ => {}
        }
        return;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        match key.code {
            KeyCode::Char('z') | KeyCode::Char('Z') => app.undo(),
            KeyCode::Char('y') | KeyCode::Char('Y') => app.redo(),
            KeyCode::Char('c') => app.copy(),
            KeyCode::Char('x') => app.cut(),
            KeyCode::Char('v') => app.start_paste(),
            KeyCode::Char('a') => app.select_all(),
            KeyCode::Char('s') => app.save(),
            KeyCode::Char('o') => app.load(),
            KeyCode::Char('n') => app.clear_canvas(),
            _ => {}
        }
        return;
    }

    match key.code {
        KeyCode::Char('q') => app.quit = true,
        KeyCode::Char('?') => app.toggle_help(),
        KeyCode::Tab => app.toggle_underlay(),
        KeyCode::Char(':') => app.open_command(),
        KeyCode::Esc => app.cancel(),
        KeyCode::Enter => app.press(),
        KeyCode::Delete => app.delete_selection(),
        KeyCode::Left => app.move_cursor(-1, 0),
        KeyCode::Right => app.move_cursor(1, 0),
        KeyCode::Up => app.move_cursor(0, -1),
        KeyCode::Down => app.move_cursor(0, 1),
        KeyCode::Char(' ') => app.press(),
        KeyCode::Char('[') => app.cycle_glyph(-1),
        KeyCode::Char(']') => app.cycle_glyph(1),
        KeyCode::Char('-') | KeyCode::Char('-') => app.adjust_brush(-1),
        KeyCode::Char('=') | KeyCode::Char('+') => app.adjust_brush(1),
        KeyCode::Char('f') => app.toggle_fill(),
        KeyCode::Char('v') => app.request_preview(),
        KeyCode::Char('p') => app.set_tool(Tool::Pencil),
        KeyCode::Char('e') => app.set_tool(Tool::Eraser),
        KeyCode::Char('l') => app.set_tool(Tool::Line),
        KeyCode::Char('r') => app.set_tool(Tool::Rect),
        KeyCode::Char('c') => app.set_tool(Tool::Circle),
        KeyCode::Char('g') => app.set_tool(Tool::Fill),
        KeyCode::Char('s') => app.set_tool(Tool::Select),
        KeyCode::Char('i') => app.set_tool(Tool::Picker),
        KeyCode::Char(c @ '1'..='8') => app.set_ink(c as usize - '1' as usize),
        KeyCode::Char('!') => app.set_ink(8),
        KeyCode::Char('@') => app.set_ink(9),
        KeyCode::Char('#') => app.set_ink(10),
        KeyCode::Char('$') => app.set_ink(11),
        KeyCode::Char('%') => app.set_ink(12),
        KeyCode::Char('^') => app.set_ink(13),
        KeyCode::Char('&') => app.set_ink(14),
        KeyCode::Char('*') => app.set_ink(15),
        _ => {}
    }
}

fn handle_input(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => app.close_command(),
        KeyCode::Enter => app.run_command(),
        KeyCode::Backspace => app.backspace(),
        KeyCode::char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => app.type_char(c),
        _ => {}
    }
}
