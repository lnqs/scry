use tokio::signal::unix::{Signal, SignalKind, signal};

#[derive(Debug, thiserror::Error)]
pub enum SignalError {
    #[error(transparent)]
    Signal(#[from] std::io::Error),
}

pub struct Shutdown {
    interrupt: Signal,
    terminate: Signal,
    quit: Signal,
}

impl Shutdown {
    pub fn setup() -> Result<Shutdown, SignalError> {
        Ok(Shutdown {
            interrupt: signal(SignalKind::interrupt())?,
            terminate: signal(SignalKind::terminate())?,
            quit: signal(SignalKind::quit())?,
        })
    }

    pub async fn recv(&mut self) {
        tokio::select! {
            _ = self.interrupt.recv() => {}
            _ = self.terminate.recv() => {}
            _ = self.quit.recv() => {}
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobControlAction {
    Suspend,
    Continue,
}

pub struct JobControl {
    terminal_stop: Signal,
    continue_: Signal,
}

impl JobControl {
    pub fn setup() -> Result<Self, SignalError> {
        Ok(Self {
            terminal_stop: signal(SignalKind::from_raw(libc::SIGTSTP))?,
            continue_: signal(SignalKind::from_raw(libc::SIGCONT))?,
        })
    }

    pub async fn recv(&mut self) -> JobControlAction {
        tokio::select! {
            _ = self.terminal_stop.recv() => JobControlAction::Suspend,
            _ = self.continue_.recv() => JobControlAction::Continue,
        }
    }

    #[allow(unsafe_code)]
    pub fn suspend_process() {
        unsafe {
            libc::raise(libc::SIGSTOP);
        }
    }
}
