use std::path::PathBuf;
use std::time::{Duration, Instant};
use tui_input::Input;

const TOAST_DURATION: u64 = 5;

#[derive(Debug, Clone)]
pub enum OverlayKind {
    Help,
    Delete(PathBuf),
    Rename(PathBuf, Input),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayPhase {
    Opening,
    Open,
    Closing,
}

#[derive(Debug, Clone)]
pub struct Overlay {
    pub kind: OverlayKind,
    pub phase: OverlayPhase,
}

impl Overlay {
    pub fn new(kind: OverlayKind) -> Self {
        Self {
            kind,
            phase: OverlayPhase::Opening,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Error,
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub kind: ToastKind,
    pub phase: OverlayPhase,
    pub message: String,
    pub expires_at: Instant,
}

impl Toast {
    pub fn new(kind: ToastKind, message: &str) -> Self {
        Self {
            kind,
            phase: OverlayPhase::Opening,
            message: message.to_owned(),
            expires_at: Instant::now() + Duration::from_secs(TOAST_DURATION),
        }
    }
}
