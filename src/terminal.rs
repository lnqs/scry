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
        if self.terminal.is_some() {
            return Ok(());
        }

        let terminal = ratatui::try_init()?;
        if let Err(error) = execute!(stdout(), EnableMouseCapture) {
            let _ = ratatui::try_restore();
            return Err(error.into());
        }

        self.terminal = Some(terminal);
        Ok(())
    }

    pub fn restore(&mut self) -> Result<(), TerminalError> {
        let Some(_) = self.terminal.take() else {
            return Ok(());
        };

        let result_mouse = execute!(stdout(), DisableMouseCapture);
        let result_terminal = ratatui::try_restore();

        Ok(result_terminal.and(result_mouse)?)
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
