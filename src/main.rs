mod app;
mod cli;
mod gallery;
mod image;
mod image_cache;
mod image_loader;
mod ui;

use app::{AppAction, AppState};
use futures_util::StreamExt;
use image_loader::ImageLoader;
use ratatui_image::picker::Picker;
use std::error::Error;
use tokio::select;
use vips::VipsInstance;

fn main() -> Result<(), Box<dyn Error>> {
    let args = cli::parse();
    let picker = Picker::from_query_stdio()?;
    let _vips = VipsInstance::new("scry", true)?;

    ratatui::run(|terminal| {
        let runtime = tokio::runtime::Runtime::new()?;
        let mut event_stream = crossterm::event::EventStream::new();

        runtime.block_on(async {
            let (image_loader, mut image_loader_results) = ImageLoader::new(picker);
            let mut app = AppState::new(image_loader, &args.image)?;

            loop {
                terminal.draw(|frame| ui::render(&mut app, frame))?;

                let action = select! {
                    Some(event) = event_stream.next() => {
                        app.handle_event(event?)?
                    }

                    Some(result) = image_loader_results.recv() => {
                        app.handle_image_load_result(result)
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
