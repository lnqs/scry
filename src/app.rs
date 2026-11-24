use crate::fs_watcher::FilesystemEvent;
use crate::gallery::{Gallery, GalleryError};
use crate::geometry::Size;
use crate::image::{DecodeMode, ImageError};
use crate::image_cache::{CacheKey, ImageCache, SharedImage};
use crate::image_loader::{ImageLoadResult, ImageLoader, JobId, Priority};
use crate::view::{DecodeModeContext, PanDirection, ViewState, ViewUpdateContext};
use crossterm::event::{Event, KeyEvent};
use crossterm::event::{KeyCode, KeyModifiers};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;

const PREFETCH_DEPTH_PRIMARY: isize = 5;
const PREFETCH_DEPTH_SECONDARY: isize = 2;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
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

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Motion {
    ZoomIn,
    ZoomOut,
    Pan(PanDirection),
    PrevImage,
    NextImage,
}

pub struct AppState {
    image_loader: ImageLoader,
    gallery: Gallery,
    image_cache: ImageCache,
    in_flight: HashMap<CacheKey, JobId>,
    image: ImageView,
    view_state: ViewState,
    image_area_cells: Size,
    font_size: Size,
    last_motion: Option<Motion>,
}

impl AppState {
    pub fn new(
        image_loader: ImageLoader,
        path: &Path,
        font_size: Size,
    ) -> Result<Self, GalleryError> {
        Ok(Self {
            image_loader,
            gallery: Gallery::new(path)?,
            image_cache: ImageCache::new(),
            in_flight: HashMap::new(),
            image: ImageView::Empty,
            view_state: ViewState::new(),
            image_area_cells: Size::default(),
            font_size,
            last_motion: None,
        })
    }

    pub fn update_image_area_cells(&mut self, cells: Size) {
        if self.image_area_cells != cells {
            self.image_area_cells = cells;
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

    pub fn view_state(&self) -> &ViewState {
        &self.view_state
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
                    self.prefetch_view_variants();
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

        match (event.code, event.modifiers) {
            (KeyCode::Esc | KeyCode::Char('q'), KeyModifiers::NONE) => AppAction::Quit,
            (KeyCode::Left | KeyCode::Char('h'), KeyModifiers::NONE) => {
                self.view_state.on_navigate();
                self.gallery.select_previous();
                self.last_motion = Some(Motion::PrevImage);
                self.update_images();
                AppAction::Redraw
            }
            (KeyCode::Right | KeyCode::Char('l'), KeyModifiers::NONE) => {
                self.view_state.on_navigate();
                self.gallery.select_next();
                self.last_motion = Some(Motion::NextImage);
                self.update_images();
                AppAction::Redraw
            }
            (KeyCode::Char('m'), KeyModifiers::NONE) => {
                self.view_state.cycle_zoom_mode();
                self.last_motion = None;
                self.update_images();
                AppAction::Redraw
            }
            (KeyCode::Char('k'), KeyModifiers::NONE) => {
                self.view_state.toggle_preserve_zoom();
                AppAction::Redraw
            }
            (KeyCode::Char('-') | KeyCode::Char('+'), KeyModifiers::NONE) => {
                if let ImageView::Ready(ref image) = self.image {
                    let ctx = self.build_view_update_context(image);
                    match event.code {
                        KeyCode::Char('-') => {
                            self.view_state.zoom_out(&ctx);
                            self.last_motion = Some(Motion::ZoomOut);
                        }
                        KeyCode::Char('+') => {
                            self.view_state.zoom_in(&ctx);
                            self.last_motion = Some(Motion::ZoomIn);
                        }
                        _ => (),
                    };
                    self.update_images();
                    return AppAction::Redraw;
                }

                AppAction::None
            }
            (KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down, KeyModifiers::SHIFT) => {
                if let ImageView::Ready(ref image) = self.image {
                    let ctx = self.build_view_update_context(image);
                    let direction = match event.code {
                        KeyCode::Left => PanDirection::Left,
                        KeyCode::Right => PanDirection::Right,
                        KeyCode::Up => PanDirection::Up,
                        KeyCode::Down => PanDirection::Down,
                        _ => PanDirection::None,
                    };
                    self.last_motion = Some(Motion::Pan(direction));
                    self.view_state.pan(direction, &ctx);
                    self.update_images();
                    return AppAction::Redraw;
                }

                AppAction::None
            }
            _ => AppAction::None,
        }
    }

    fn update_images(&mut self) {
        let canceled_jobs = self.image_loader.clear_queue();
        if !canceled_jobs.is_empty() {
            let canceled_jobs: HashSet<_> = canceled_jobs.into_iter().collect();
            self.in_flight.retain(|_, id| !canceled_jobs.contains(id));
        }

        let Some(path) = self.gallery().current().map(Path::to_path_buf) else {
            self.image = ImageView::Empty;
            return;
        };

        let ctx = self.build_decode_mode_context();
        let decode_mode = self.view_state.get_decode_mode(&ctx);
        let cache_key = match CacheKey::from_path(&path, &decode_mode) {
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
                    let ctx = self.build_decode_mode_context();
                    let decode_mode = self.view_state.get_decode_mode(&ctx);
                    let job_id =
                        self.image_loader
                            .request(Priority::Foreground, &path, &decode_mode);
                    self.in_flight.insert(cache_key, job_id);
                    self.image = ImageView::Loading(job_id);
                }
            },
        };

        self.prefetch_file_neighbors();
        self.prefetch_view_variants();
    }

    fn prefetch_file_neighbors(&mut self) {
        let range = match self.last_motion {
            Some(Motion::NextImage) => -PREFETCH_DEPTH_SECONDARY..=PREFETCH_DEPTH_PRIMARY,
            Some(Motion::PrevImage) => -PREFETCH_DEPTH_PRIMARY..=PREFETCH_DEPTH_SECONDARY,
            _ => -PREFETCH_DEPTH_SECONDARY..=PREFETCH_DEPTH_SECONDARY,
        };

        let decode_ctx = self.build_decode_mode_context();
        let mut view_state = self.view_state.clone();
        view_state.on_navigate();
        let decode_mode = view_state.get_decode_mode(&decode_ctx);
        for step in range {
            if let Some(path) = self.gallery.peek_at_offset(step).map(Path::to_path_buf) {
                self.prefetch(&path, &decode_mode);
            }
        }
    }

    fn prefetch_view_variants(&mut self) {
        let ImageView::Ready(image) = &self.image else {
            return;
        };

        let Some(path) = self.gallery().current().map(Path::to_path_buf) else {
            return;
        };

        let update_ctx = self.build_view_update_context(image);
        let decode_ctx = self.build_decode_mode_context();

        let motions = [
            Motion::ZoomIn,
            Motion::ZoomOut,
            Motion::Pan(PanDirection::Left),
            Motion::Pan(PanDirection::Right),
            Motion::Pan(PanDirection::Up),
            Motion::Pan(PanDirection::Down),
        ];

        for motion in motions {
            let range = match self.last_motion {
                Some(last) if last == motion => 0..PREFETCH_DEPTH_PRIMARY,
                _ => 0..PREFETCH_DEPTH_SECONDARY,
            };

            let mut view = self.view_state.clone();
            for _ in range {
                match motion {
                    Motion::ZoomIn => view.zoom_in(&update_ctx),
                    Motion::ZoomOut => view.zoom_out(&update_ctx),
                    Motion::Pan(direction) => view.pan(direction, &update_ctx),
                    _ => {}
                }
                self.prefetch(&path, &view.get_decode_mode(&decode_ctx));
            }
        }
    }

    fn prefetch(&mut self, path: &Path, decode_mode: &DecodeMode) {
        if let Ok(cache_key) = CacheKey::from_path(path, decode_mode)
            && !self.in_flight.contains_key(&cache_key)
            && !self.image_cache.contains(&cache_key)
        {
            let job = self
                .image_loader
                .request(Priority::Prefetch, path, decode_mode);
            self.in_flight.insert(cache_key, job);
        }
    }

    fn build_view_update_context(&self, image: &SharedImage) -> ViewUpdateContext {
        ViewUpdateContext {
            image_px: image.borrow().dimensions(),
            area_cells: self.image_area_cells,
            font_size: self.font_size,
        }
    }

    fn build_decode_mode_context(&self) -> DecodeModeContext {
        DecodeModeContext {
            area_cells: self.image_area_cells,
            font_size: self.font_size,
        }
    }
}
