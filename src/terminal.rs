use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crossterm::execute;
use ratatui::DefaultTerminal;
use std::io::stdout;

#[derive(Debug, thiserror::Error)]
pub enum TerminalError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub struct TerminalSession {
    terminal: Option<DefaultTerminal>,
}

impl TerminalSession {
    pub fn new() -> Self {
        Self { terminal: None }
    }

    pub fn enter(&mut self) -> Result<(), TerminalError> {
        if self.terminal.is_none() {
            self.terminal = Some(ratatui::init());
            execute!(stdout(), EnableMouseCapture)?;
        }
        Ok(())
    }

    pub fn restore(&mut self) -> Result<(), TerminalError> {
        if self.terminal.is_some() {
            execute!(stdout(), DisableMouseCapture)?;
            ratatui::restore();
            self.terminal = None;
        }
        Ok(())
    }

    pub fn terminal(&mut self) -> Option<&mut DefaultTerminal> {
        self.terminal.as_mut()
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}
