use crate::gallery::Gallery;
use crate::image::Image;
use crossterm::event::KeyCode;
use crossterm::event::{Event, KeyEvent};
use ratatui_image::picker::Picker;
use std::error::Error;
use std::path::Path;

#[derive(Debug, PartialEq, Eq)]
pub enum AppAction {
    Continue,
    Quit,
}

pub struct AppState {
    picker: Picker,
    gallery: Gallery,
    image: Option<Image>,
}

impl AppState {
    pub fn new(path: &Path) -> Result<Self, Box<dyn Error>> {
        let mut instance = Self {
            picker: Picker::from_query_stdio()?,
            gallery: Gallery::new(path)?,
            image: None,
        };
        instance.update_image();
        Ok(instance)
    }

    pub fn gallery(&self) -> &Gallery {
        &self.gallery
    }

    pub fn image(&self) -> Option<&Image> {
        self.image.as_ref()
    }

    pub fn image_mut(&mut self) -> Option<&mut Image> {
        self.image.as_mut()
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
            KeyCode::Esc | KeyCode::Char('q') => Ok(AppAction::Quit),
            KeyCode::Left | KeyCode::Char('h') => {
                self.previous_image();
                Ok(AppAction::Continue)
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.next_image();
                Ok(AppAction::Continue)
            }
            _ => Ok(AppAction::Continue),
        }
    }

    fn next_image(&mut self) {
        self.gallery.next();
        self.update_image();
    }

    fn previous_image(&mut self) {
        self.gallery.previous();
        self.update_image();
    }

    fn update_image(&mut self) {
        self.image = self
            .gallery
            .current()
            .and_then(|p| Image::new(&self.picker, p).ok());
    }
}
