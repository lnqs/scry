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
    kind: OverlayKind,
    phase: OverlayPhase,
}

impl Overlay {
    pub fn new(kind: OverlayKind) -> Self {
        Self {
            kind,
            phase: OverlayPhase::Opening,
        }
    }

    pub fn phase(&self) -> OverlayPhase {
        self.phase
    }

    pub fn update_phase(&mut self, phase: OverlayPhase) {
        self.phase = phase;
    }

    pub fn kind(&self) -> &OverlayKind {
        &self.kind
    }

    pub fn kind_mut(&mut self) -> &mut OverlayKind {
        &mut self.kind
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ToastKind {
    Info,
    Error,
}

#[derive(Debug, Clone)]
pub struct Toast {
    kind: ToastKind,
    phase: OverlayPhase,
    message: String,
    expires_at: Instant,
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

    pub fn phase(&self) -> OverlayPhase {
        self.phase
    }

    pub fn update_phase(&mut self, phase: OverlayPhase) {
        self.phase = phase;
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
