mod app;
mod cli;
mod gallery;
mod image;
mod image_cache;
mod image_loader;
mod ui;
mod vips_formats;

use app::{AppAction, AppState};
use futures_util::StreamExt;
use image_loader::ImageLoader;
use ratatui_image::picker::Picker;
use tokio::select;
use vips::VipsInstance;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("failed to query terminal graphics capabilities: {0}")]
    Picker(#[from] ratatui_image::errors::Errors),

    #[error("failed to initialize libvips: {0}")]
    VipsInit(#[from] vips::Error),

    #[error(transparent)]
    Gallery(#[from] crate::gallery::GalleryError),

    // Runtime::new, terminal.draw, and EventStream all use this.
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), AppError> {
    let args = cli::parse();
    let picker = Picker::from_query_stdio()?;
    let _vips = VipsInstance::new("scry", true)?;

    ratatui::run(|terminal| {
        let runtime = tokio::runtime::Runtime::new()?;
        let mut event_stream = crossterm::event::EventStream::new();

        runtime.block_on(async {
            let (image_loader, mut image_loader_results) = ImageLoader::new(picker);
            let mut app = AppState::new(image_loader, &args.path)?;

            terminal.draw(|frame| ui::render(&mut app, frame))?;

            loop {
                let action = select! {
                    Some(event) = event_stream.next() => {
                        app.handle_event(event?)
                    }

                    Some(result) = image_loader_results.recv() => {
                        app.handle_image_load_result(result)
                    }
                };

                match action {
                    AppAction::None => (),
                    AppAction::Redraw => {
                        terminal.draw(|frame| ui::render(&mut app, frame))?;
                    }
                    AppAction::Quit => break Ok(()),
                }
            }
        })
    })
}
