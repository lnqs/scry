mod app;
mod cli;
mod events;
mod fs_watcher;
mod gallery;
mod geometry;
mod image;
mod image_cache;
mod image_loader;
mod keybindings;
mod ui;
mod view;
mod vips_formats;

use crate::ui::UiState;
use app::{AppAction, AppState};
use fs_watcher::FilesystemWatcher;
use futures_util::StreamExt;
use geometry::Size;
use image_loader::ImageLoader;
use ratatui::DefaultTerminal;
use ratatui_image::picker::Picker;
use tokio::select;
use vips::VipsInstance;

// We run 3 decode jobs in parallel anyway, additionally increasing this doesn't bring much
// performance gain while increasing memory pressure
const VIPS_CONCURRENCY: i32 = 1;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("failed to query terminal graphics capabilities: {0}")]
    Picker(#[from] ratatui_image::errors::Errors),

    #[error("failed to initialize libvips: {0}")]
    VipsInit(#[from] vips::Error),

    #[error(transparent)]
    Gallery(#[from] crate::gallery::GalleryError),

    #[error(transparent)]
    FilesystemWatcher(#[from] crate::fs_watcher::FilesystemWatcherError),

    #[error(transparent)]
    Ui(#[from] crate::ui::UiError),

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
    vips::set_concurrency(VIPS_CONCURRENCY);

    ratatui::run(|terminal| {
        let runtime = tokio::runtime::Runtime::new()?;
        let mut event_stream = crossterm::event::EventStream::new();

        runtime.block_on(async {
            let font_size = picker.font_size();
            let (image_loader, mut image_loader_results) = ImageLoader::new(picker);
            let mut app = AppState::new(
                image_loader,
                &args.path,
                Size::new(font_size.width.into(), font_size.height.into()),
            )?;
            let (_fs_watcher, mut fs_watcher_events) = FilesystemWatcher::new(app.directory())?;

            let ui_state = UiState::from_terminal_size(terminal.size()?.into())?;
            let mut action = app.update(ui_state.into());

            while handle_action(terminal, &mut app, action)? {
                action = select! {
                    Some(event) = event_stream.next() => {
                        app.update(event?.into())
                    }

                    Some(event) = image_loader_results.recv() => {
                        app.update(event.into())
                    }

                    Some(event) = fs_watcher_events.recv() => {
                        app.update(event.into())
                    }
                };
            }

            Ok(())
        })
    })
}

fn handle_action(
    terminal: &mut DefaultTerminal,
    app: &mut AppState,
    action: AppAction,
) -> Result<bool, AppError> {
    let mut current_action = action;

    while current_action == AppAction::Redraw {
        let ui_state = render(terminal, app)?;
        current_action = app.update(ui_state.into());
    }

    Ok(current_action != AppAction::Quit)
}

fn render(terminal: &mut DefaultTerminal, app: &AppState) -> Result<UiState, AppError> {
    let mut ui_state = UiState::default();

    terminal.draw(|frame| {
        ui_state = ui::render(app, frame);
    })?;

    Ok(ui_state)
}
