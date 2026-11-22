use crate::fs_watcher::FilesystemEvent;
use crate::gallery::{Gallery, GalleryError};
use crate::image::ImageError;
use crate::image_cache::{CacheKey, ImageCache, SharedImage};
use crate::image_loader::{ImageLoadResult, ImageLoader, JobId};
use crossterm::event::KeyCode;
use crossterm::event::{Event, KeyEvent};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

#[derive(Debug, PartialEq, Eq)]
pub enum AppAction {
    None,
    Redraw,
    Quit,
}

pub enum ImageView {
    Empty,
    Loading(JobId),
    Ready(SharedImage),
    Failed(ImageError),
}

pub struct AppState {
    image_loader: ImageLoader,
    gallery: Gallery,
    image_cache: ImageCache,
    in_flight: HashMap<CacheKey, JobId>,
    image: ImageView,
    image_area_cell_size: (u16, u16),
}

impl AppState {
    pub fn new(image_loader: ImageLoader, path: &Path) -> Result<Self, GalleryError> {
        Ok(Self {
            image_loader,
            gallery: Gallery::new(path)?,
            image_cache: ImageCache::new(),
            in_flight: HashMap::new(),
            image: ImageView::Empty,
            image_area_cell_size: (0, 0),
        })
    }

    pub fn update_image_area_cell_size(&mut self, width: u16, height: u16) {
        if self.image_area_cell_size.0 != width || self.image_area_cell_size.1 != height {
            self.image_area_cell_size = (width, height);
            self.image_cache.clear();
            self.update_images();
        }
    }

    pub fn directory(&self) -> &Path {
        self.gallery.directory()
    }

    pub fn gallery(&self) -> &Gallery {
        &self.gallery
    }

    pub fn image(&self) -> &ImageView {
        &self.image
    }

    pub fn handle_terminal_event(&mut self, event: Event) -> AppAction {
        match event {
            Event::Key(key_event) => self.handle_key_event(key_event),
            Event::Resize(..) => AppAction::Redraw,
            _ => AppAction::None,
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
                    return AppAction::Redraw;
                }
            }
            Err(error) => {
                if let ImageView::Loading(id) = self.image
                    && id == result.id
                {
                    self.image = ImageView::Failed(error);
                    return AppAction::Redraw;
                }
            }
        };

        AppAction::None
    }

    pub fn handle_filesystem_event(&mut self, event: FilesystemEvent) -> AppAction {
        match event {
            FilesystemEvent::Changed(paths) => {
                self.gallery.update(paths);
            }
            FilesystemEvent::Rescan => {
                let _ = self.gallery.rescan();
            }
        }
        self.update_images();
        AppAction::Redraw
    }

    fn handle_key_event(&mut self, event: KeyEvent) -> AppAction {
        if !event.is_press() {
            return AppAction::None;
        }

        match event.code {
            KeyCode::Esc | KeyCode::Char('q') => AppAction::Quit,
            KeyCode::Left | KeyCode::Char('h') => {
                self.previous_image();
                AppAction::Redraw
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.next_image();
                AppAction::Redraw
            }
            _ => AppAction::None,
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

        let cache_key = match CacheKey::from_path(&path) {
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
                    let job_id = self.image_loader.request(
                        &path,
                        self.image_area_cell_size.0,
                        self.image_area_cell_size.1,
                    );
                    self.in_flight.insert(cache_key, job_id);
                    self.image = ImageView::Loading(job_id);
                }
            },
        };

        for n in -2..3 {
            self.prefetch_neighbor(n);
        }
    }

    fn prefetch_neighbor(&mut self, offset: isize) {
        if let Some(path) = self.gallery().peek_at_offset(offset)
            && let Ok(cache_key) = CacheKey::from_path(path)
            && !self.in_flight.contains_key(&cache_key)
            && !self.image_cache.contains(&cache_key)
        {
            let job = self.image_loader.request(
                path,
                self.image_area_cell_size.0,
                self.image_area_cell_size.1,
            );
            self.in_flight.insert(cache_key, job);
        }
    }
}
