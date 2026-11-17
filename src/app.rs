use crate::image::Image;
use crossterm::event::KeyCode;
use crossterm::event::{Event, KeyEvent};
use ratatui_image::picker::Picker;
use std::error::Error;
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub enum AppAction {
    Continue,
    Quit,
}

pub struct AppState {
    pub image: Image,
}

impl AppState {
    pub fn new(image_path: PathBuf) -> Result<Self, Box<dyn Error>> {
        let picker = Picker::from_query_stdio()?;
        let image = Image::new(&picker, &image_path)?;
        Ok(Self { image })
    }

    pub fn handle_event(&mut self, event: Event) -> Result<AppAction, Box<dyn Error>> {
        match event {
            Event::Key(key_event) => self.handle_key_event(key_event),
            _ => Ok(AppAction::Continue),
        }
    }

    fn handle_key_event(&mut self, event: KeyEvent) -> Result<AppAction, Box<dyn Error>> {
        if !event.is_press() {
            return Ok(AppAction::Continue);
        }

        match event.code {
            KeyCode::Esc => Ok(AppAction::Quit),
            KeyCode::Char('q') => Ok(AppAction::Quit),
            _ => Ok(AppAction::Continue),
        }
    }
}
