mod app;
mod cli;
mod gallery;
mod image;
mod ui;

use app::{AppAction, AppState};
use futures_util::StreamExt;
use std::error::Error;
use tokio::select;

fn main() -> Result<(), Box<dyn Error>> {
    let args = cli::parse();
    let mut app = AppState::new(&args.image)?;

    ratatui::run(|terminal| {
        let runtime = tokio::runtime::Runtime::new()?;
        let mut event_stream = crossterm::event::EventStream::new();

        runtime.block_on(async {
            loop {
                terminal.draw(|frame| ui::render(&mut app, frame))?;

                let action = select! {
                    Some(event) = event_stream.next() => {
                        app.handle_event(event?)?
                    }
                };

                match action {
                    AppAction::Continue => (),
                    AppAction::Quit => break Ok(()),
                }
            }
        })
    })
}
