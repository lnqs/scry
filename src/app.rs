use crate::gallery::Gallery;
use crate::image::Image;
use crate::image_loader::{ImageLoadJob, ImageLoadResult, ImageLoader};
use crossterm::event::KeyCode;
use crossterm::event::{Event, KeyEvent};
use std::error::Error;
use std::path::Path;

#[derive(Debug, PartialEq, Eq)]
pub enum AppAction {
    Continue,
    Quit,
}

pub enum ImageView {
    Empty,
    Loading(ImageLoadJob),
    Ready(Box<Image>),
    Failed(Box<dyn Error>),
}

pub struct AppState {
    image_loader: ImageLoader,
    gallery: Gallery,
    image: ImageView,
}

impl AppState {
    pub fn new(image_loader: ImageLoader, path: &Path) -> Result<Self, Box<dyn Error>> {
        let mut instance = Self {
            image_loader,
            gallery: Gallery::new(path)?,
            image: ImageView::Empty,
        };
        instance.request_current_image();
        Ok(instance)
    }

    pub fn gallery(&self) -> &Gallery {
        &self.gallery
    }

    pub fn image(&self) -> &ImageView {
        &self.image
    }

    pub fn image_mut(&mut self) -> &mut ImageView {
        &mut self.image
    }

    pub fn handle_event(&mut self, event: Event) -> Result<AppAction, Box<dyn Error>> {
        match event {
            Event::Key(key_event) => self.handle_key_event(key_event),
            _ => Ok(AppAction::Continue),
        }
    }

    pub fn handle_image_load_result(&mut self, result: ImageLoadResult) -> AppAction {
        if let ImageView::Loading(ref job) = self.image
            && job.id == result.id
        {
            match result.image {
                Ok(image) => self.image = ImageView::Ready(Box::new(image)),
                Err(error) => self.image = ImageView::Failed(error),
            }
        }

        AppAction::Continue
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
        self.request_current_image();
    }

    fn previous_image(&mut self) {
        self.gallery.previous();
        self.request_current_image();
    }

    fn request_current_image(&mut self) {
        match self.gallery().current() {
            Some(path) => {
                let job = self.image_loader.request(path);
                self.image = ImageView::Loading(job);
            }
            None => self.image = ImageView::Empty,
        }
    }
}
