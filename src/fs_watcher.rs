use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{Config, DebouncedEventBatch, Debouncer, new_debouncer_opt};
use std::path::{Path, PathBuf};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

#[derive(Debug, thiserror::Error)]
pub enum FilesystemWatcherError {
    #[error("failed to watch directory: {0}")]
    Io(#[from] notify::Error),
}

#[derive(Debug, Clone)]
pub enum FilesystemEvent {
    Changed(Vec<PathBuf>),
    Rescan,
}

pub struct FilesystemWatcher {
    _debouncer: Debouncer<RecommendedWatcher>,
}

impl FilesystemWatcher {
    pub fn new(
        path: &Path,
    ) -> Result<(Self, UnboundedReceiver<FilesystemEvent>), FilesystemWatcherError> {
        let (tx, rx) = unbounded_channel::<FilesystemEvent>();

        let mut debouncer =
            new_debouncer_opt::<_, RecommendedWatcher>(Config::default(), move |message| {
                match message {
                    Ok(DebouncedEventBatch::Events(events)) => {
                        let paths = events.into_iter().map(|e| e.path).collect();
                        let _ = tx.send(FilesystemEvent::Changed(paths));
                    }
                    Ok(DebouncedEventBatch::Rescan) | Err(_) => {
                        let _ = tx.send(FilesystemEvent::Rescan);
                    }
                    Ok(_) => {}
                }
            })?;
        debouncer
            .watcher()
            .watch(path, RecursiveMode::NonRecursive)?;

        Ok((
            Self {
                _debouncer: debouncer,
            },
            rx,
        ))
    }
}
