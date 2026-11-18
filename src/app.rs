use crate::gallery::Gallery;
use crate::image::ImageQuality;
use crate::image_cache::{CacheKey, ImageCache, SharedImage};
use crate::image_loader::{ImageLoadResult, ImageLoader, JobId};
use crossterm::event::KeyCode;
use crossterm::event::{Event, KeyEvent};
use std::cell::RefCell;
use std::collections::HashMap;
use std::error::Error;
use std::path::Path;
use std::rc::Rc;

#[derive(Debug, PartialEq, Eq)]
pub enum AppAction {
    Continue,
    Quit,
}

pub enum ImageView {
    Empty,
    Loading(JobId),
    Ready(SharedImage),
    Failed(Box<dyn Error>),
}

pub struct AppState {
    image_loader: ImageLoader,
    gallery: Gallery,
    image_cache: ImageCache,
    in_flight: HashMap<CacheKey, JobId>,
    image: ImageView,
}

impl AppState {
    pub fn new(image_loader: ImageLoader, path: &Path) -> Result<Self, Box<dyn Error>> {
        let mut instance = Self {
            image_loader,
            gallery: Gallery::new(path)?,
            image_cache: ImageCache::new(),
            in_flight: HashMap::new(),
            image: ImageView::Empty,
        };
        instance.update_images();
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
        let key = self
            .in_flight
            .iter()
            .find(|(_, id)| **id == result.id)
            .map(|(k, _)| k.clone())
            .expect("unexpected image loader result");
        self.in_flight.remove(&key);

        match result.image {
            Ok(image) => {
                let shared_image = Rc::new(RefCell::new(image));
                self.image_cache.put(key, shared_image.clone());

                if let ImageView::Loading(id) = self.image
                    && id == result.id
                {
                    self.image = ImageView::Ready(shared_image.clone());
                }
            }
            Err(error) => {
                if let ImageView::Loading(id) = self.image
                    && id == result.id
                {
                    self.image = ImageView::Failed(error);
                }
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
        self.gallery.select_next();
        self.update_images();
    }

    fn previous_image(&mut self) {
        self.gallery.select_previous();
        self.update_images();
    }

    fn update_images(&mut self) {
        let Some(path) = self.gallery().current().map(Path::to_path_buf) else {
            self.image = ImageView::Empty;
            return;
        };

        let cache_key = match CacheKey::from_path(&path, ImageQuality::Reduced) {
            Ok(key) => key,
            Err(error) => {
                self.image = ImageView::Failed(error);
                return;
            }
        };

        match self.image_cache.get(&cache_key) {
            Some(image) => self.image = ImageView::Ready(image.clone()),
            None => match self.in_flight.get(&cache_key) {
                Some(job_id) => self.image = ImageView::Loading(*job_id),
                None => {
                    let job_id = self.image_loader.request(&path);
                    self.in_flight.insert(cache_key, job_id);
                    self.image = ImageView::Loading(job_id);
                }
            },
        };

        for n in -2..5 {
            self.prefetch_neighbor(n);
        }
    }

    fn prefetch_neighbor(&mut self, offset: isize) {
        if let Some(path) = self.gallery().peek_at_offset(offset)
            && let Ok(cache_key) = CacheKey::from_path(path, ImageQuality::Reduced)
            && !self.in_flight.contains_key(&cache_key)
            && !self.image_cache.contains(&cache_key)
        {
            let job = self.image_loader.request(path);
            self.in_flight.insert(cache_key, job);
        }
    }
}
