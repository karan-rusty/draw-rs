mod app;
mod canvas;
mod color;
mod geom;
mod input;
mod kitty;
mod terminal;
mod theme;
mod ui;
mod underlay;

use std::io;
use std::time::Duration;

use crossterm::event;
use ratatui::DefaultTerminal;

use app::App;

const FRAME: Duration = Duration::from_millis(80);

fn main() -> io::Result<()> {
    let mut terminal = terminal::init()?;
    let result = run(&mut terminal);
    terminal::restore()?;
    result
}

fn run(terminal: &mut DefaultTerminal) -> io::Result<()> {
    let mut app = App::new();
    while !app.quit {
        terminal.draw(|frame| ui::draw(frame, &mut app))?;

        if event::poll(FRAME)? {
            input::handle(&mut app, event::read()?);
        }
        if std::mem::take(&mut app.preview_requested)
            && let Some(image) = &app.image
        {
            Kitty::show(terminal, image)?;
        }
    }
    Ok(())
}
