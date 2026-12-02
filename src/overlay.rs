use std::path::PathBuf;
use std::time::{Duration, Instant};
use tui_input::Input;

const TOAST_DURATION: u64 = 5;

#[derive(Debug, Clone)]
pub enum Overlay {
    None,
    Help,
    Delete(PathBuf),
    Rename(PathBuf, Input),
}

#[derive(Debug, Clone, Copy)]
pub enum ToastKind {
    Info,
    Error,
}

#[derive(Debug, Clone)]
pub struct Toast {
    kind: ToastKind,
    message: String,
    expires_at: Instant,
}

impl Toast {
    pub fn new(kind: ToastKind, message: &str) -> Self {
        Self {
            kind,
            message: message.to_owned(),
            expires_at: Instant::now() + Duration::from_secs(TOAST_DURATION),
        }
    }

    pub fn kind(&self) -> ToastKind {
        self.kind
    }

    pub fn message(&self) -> &str {
        &self.message
    }
    pub fn expires_at(&self) -> Instant {
        self.expires_at
    }
}
