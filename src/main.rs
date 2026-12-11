mod app;
mod cli;
mod events;
mod fs_ops;
mod fs_watcher;
mod gallery;
mod geometry;
mod image;
mod image_cache;
mod image_loader;
mod image_state;
mod image_viewport;
mod keybindings;
mod overlay;
mod signals;
mod terminal;
mod ui;
mod vips_formats;

use crate::overlay::OverlayPhase;
use crate::ui::RenderResult;
use crate::ui::effects::Effects;
use app::{App, AppAction, AppState};
use events::Event;
use fs_watcher::FilesystemWatcher;
use futures_util::StreamExt;
use geometry::Size;
use image_loader::ImageLoader;
use ratatui::DefaultTerminal;
use ratatui_image::picker::{Picker, ProtocolType};
use signals::{JobControl, JobControlAction, Shutdown};
use std::time::{Duration, Instant};
use terminal::TerminalSession;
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
    Terminal(#[from] crate::terminal::TerminalError),

    #[error(transparent)]
    Gallery(#[from] crate::gallery::GalleryError),

    #[error(transparent)]
    FilesystemWatcher(#[from] crate::fs_watcher::FilesystemWatcherError),

    #[error(transparent)]
    Ui(#[from] crate::ui::UiError),

    #[error(transparent)]
    Clipboard(#[from] crate::app::ClipboardError),

    #[error(transparent)]
    Signal(#[from] crate::signals::SignalError),

    // terminal.draw and EventStream use this.
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

#[tokio::main]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), AppError> {
    let args = cli::parse();
    let picker = Picker::from_query_stdio()?;
    let mut halfblock_picker = picker.clone();
    halfblock_picker.set_protocol_type(ProtocolType::Halfblocks);
    let _vips = VipsInstance::new("scry", true)?;
    vips::set_concurrency(VIPS_CONCURRENCY);
    let mut shutdown_signals = Shutdown::setup()?;
    let mut job_control = JobControl::setup()?;

    let mut session = TerminalSession::new();
    session.enter()?;

    let mut event_stream = crossterm::event::EventStream::new();

    let font_size = picker.font_size();
    let (image_loader, mut image_loader_results) = ImageLoader::new(picker, halfblock_picker);
    let mut app = App::new(
        image_loader,
        &args.path,
        Size::new(font_size.width.into(), font_size.height.into()),
    )?;
    let (_fs_watcher, mut fs_watcher_events) =
        FilesystemWatcher::new(app.state().gallery.directory())?;
    let mut effects = Effects::new();

    let terminal = session.terminal().expect("terminal not initialized");
    let render_result = RenderResult::from_terminal_size(terminal.size()?.into())?;
    let mut action = app.update(Event::from_render_result(render_result));
    let mut last_frame = Instant::now();

    while handle_action(
        &mut session,
        &mut app,
        &mut effects,
        action,
        last_frame.elapsed(),
    )? {
        last_frame = Instant::now();

        let state = app.state();
        let toast_deadline = state
            .toast
            .as_ref()
            .filter(|t| !matches!(t.phase, OverlayPhase::Closing))
            .map(|t| t.expires_at);
        let tick = (effects.any_running() || app.state().image.is_loading())
            .then_some(Duration::from_millis(Effects::FRAME_DELTA_MS));

        action = select! {
            Some(event) = event_stream.next() => {
                app.update(Event::from_terminal(event?, state.overlay.as_ref(), app.mouse_areas(), &state.pointer_state))
            }

            Some(event) = image_loader_results.recv() => {
                app.update(Event::from_image_loader(event))
            }

            Some(event) = fs_watcher_events.recv() => {
                app.update(Event::from_filesystem_change(event))
            }

            Some(_) = conditional_sleep_until(toast_deadline) => {
                app.update(Event::ToastExpired)
            }

            Some(_) = conditional_sleep(tick) => {
                app.update(Event::Tick)
            }

            _ = shutdown_signals.recv() => {
                AppAction::Quit
            }

            job_action = job_control.recv() => {
                match job_action {
                    JobControlAction::Suspend => AppAction::Suspend,
                    JobControlAction::Continue => AppAction::Continue,
                }
            }
        };
    }

    Ok(())
}

fn handle_action(
    session: &mut TerminalSession,
    app: &mut App,
    effects: &mut Effects,
    action: AppAction,
    delta: Duration,
) -> Result<bool, AppError> {
    let mut current_action = action;
    let mut delta = delta;

    loop {
        match current_action {
            AppAction::None => return Ok(true),
            AppAction::Redraw => {
                let terminal = session.terminal().expect("terminal not initialized");
                let render_result = render(terminal, app.state(), effects, delta)?;
                current_action = app.update(Event::from_render_result(render_result));
                delta = Duration::ZERO;
            }
            AppAction::Quit => return Ok(false),
            AppAction::Suspend => {
                session.restore()?;
                JobControl::suspend_process();
                session.enter()?;
                current_action = AppAction::Redraw;
            }
            AppAction::Continue => {
                session.enter()?;
                current_action = AppAction::Redraw;
            }
        }
    }
}

fn render(
    terminal: &mut DefaultTerminal,
    state: &AppState,
    effects: &mut Effects,
    delta: Duration,
) -> Result<RenderResult, AppError> {
    let mut ui_state = RenderResult::default();

    terminal.draw(|frame| {
        ui_state = ui::render(state, effects, frame, delta);
    })?;

    Ok(ui_state)
}

async fn conditional_sleep_until(t: Option<Instant>) -> Option<()> {
    match t {
        Some(timer) => {
            let _: () = tokio::time::sleep_until(timer.into()).await;
            Some(())
        }
        None => None,
    }
}

async fn conditional_sleep(d: Option<Duration>) -> Option<()> {
    match d {
        Some(duration) => {
            let _: () = tokio::time::sleep(duration).await;
            Some(())
        }
        None => None,
    }
}
