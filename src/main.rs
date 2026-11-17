mod app;
mod cli;
mod gallery;
mod image;
mod ui;

use app::{AppAction, AppState};
use crossterm::event;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let args = cli::parse();
    let mut app = AppState::new(&args.image)?;

    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| ui::render(&mut app, frame))?;
            match app.handle_event(event::read()?)? {
                AppAction::Continue => {}
                AppAction::Quit => break Ok(()),
            }
        }
    })
}
