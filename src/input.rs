use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use crate::app::{App, Tool};

pub fn handle(app: &mut App, event: Event) {
    match event {
        Event::Key(key) if key.kind != KeyEventKind::Release => handle_key(app, key),
        Event::Mouse(mouse) => handle_mouse(app, mouse),
        _ => {}
    }
}

fn handle_mouse(app: &mut App, mouse: MouseEvent) {
    if app.command().is_some() {
        return;
    }
    if app.help_open() {
        if matches!(mouse.kind, MouseEventKind::Down(_)) {
            app.close_help();
        }
        return;
    }
    match mouse.kind {
        MouseEventKind::Down(button @ (MouseButton::Left | MouseButton::Right)) => {
            app.mouse_down(mouse.column, mouse.row, button)
        }
        MouseEventKind::Drag(MouseButton::Left | MouseButton::Right) => {
            app.mouse_drag(mouse.column, mouse.row)
        }
        MouseEventKind::Up(_) => app.mouse_up(),
        MouseEventKind::Moved => app.mouse_move(mouse.column, mouse.row),
        MouseEventKind::ScrollUp => app.scroll(true),
        MouseEventKind::ScrollDown => app.scroll(false),
        _ => {}
    }
}

fn handle_key(app: &mut App, key: KeyEvent) {
    if app.command().is_some() {
        handle_command_key(app, key);
        return;
    }

    if app.help_open() {
        if matches!(key.code, KeyCode::Esc | KeyCode::Char('?' | 'q')) {
            app.close_help();
        }
        return;
    }

    if key.modifiers.contains(KeyModifiers::CONTROL) {
        match key.code {
            KeyCode::Char('z' | 'Z') => app.undo(),
            KeyCode::Char('y' | 'Y') => app.redo(),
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
        KeyCode::Enter | KeyCode::Char(' ') => app.press(),
        KeyCode::Delete | KeyCode::Backspace => app.delete_selection(),
        KeyCode::Left => app.move_cursor(-1, 0),
        KeyCode::Right => app.move_cursor(1, 0),
        KeyCode::Up => app.move_cursor(0, -1),
        KeyCode::Down => app.move_cursor(0, 1),
        KeyCode::Char('[') => app.cycle_glyph(-1),
        KeyCode::Char(']') => app.cycle_glyph(1),
        KeyCode::Char('-' | '_') => app.adjust_brush(-1),
        KeyCode::Char('=' | '+') => app.adjust_brush(1),
        KeyCode::Char('f') => app.toggle_fill(),
        KeyCode::Char('v') => app.request_preview(),
        KeyCode::Char(c) => {
            if let Some(tool) = Tool::ALL.into_iter().find(|tool| tool.key() == c) {
                app.set_tool(tool);
            } else if let Some(index) = palette_key(c) {
                app.set_ink(index);
            }
        }
        _ => {}
    }
}

fn palette_key(c: char) -> Option<usize> {
    "12345678!@#$%^&*".chars().position(|k| k == c)
}

fn handle_command_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => app.close_command(),
        KeyCode::Enter => app.run_command(),
        KeyCode::Backspace => app.backspace(),
        KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => app.type_char(c),
        _ => {}
    }
}
