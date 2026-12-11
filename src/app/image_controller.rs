use crate::app::AppState;
use crate::image::{DecodeMode, ImageTag, SharedImage};
use crate::image_cache::ImageCache;
use crate::image_loader::{ImageLoadResult, ImageLoader, Priority};
use crate::image_state::ImageState;
use crate::image_viewport::{PanDirection, ZoomDirection};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

const PREFETCH_DEPTH_PRIMARY: isize = 5;
const PREFETCH_DEPTH_SECONDARY: isize = 2;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Motion {
    Navigate(isize),
    Zoom(ZoomDirection),
    Pan(PanDirection),
}

pub struct ImageController {
    image_loader: ImageLoader,
    image_cache: ImageCache,
    last_motion: Option<Motion>,
}

impl ImageController {
    pub fn new(image_loader: ImageLoader) -> Self {
        Self {
            image_loader,
            image_cache: ImageCache::new(),
            last_motion: None,
        }
    }

    pub fn update_images(&mut self, state: &AppState, cause: Option<Motion>) -> ImageState {
        if cause.is_some() {
            self.last_motion = cause;
        }
        self.image_loader.clear_queue();

        let Some(path) = state.gallery.current().map(Path::to_path_buf) else {
            return ImageState::Empty;
        };

        let ctx = state.decode_mode_context();
        let decode_mode = state.viewport.get_decode_mode(&ctx);
        let tag = match ImageTag::from_path(&path, &decode_mode) {
            Ok(tag) => tag,
            Err(error) => {
                return ImageState::Failed(error);
            }
        };

        let view = match self.image_cache.get(&tag) {
            Some(image) => {
                self.prefetch_view_variants(image.clone(), state);
                ImageState::Ready(image.clone())
            }
            None => {
                self.image_loader
                    .request(&tag, Priority::Foreground, &path, &decode_mode);

                match state.image {
                    ImageState::Ready(ref image) | ImageState::Updating(ref image, _)
                        if image.borrow().tag().path() == tag.path() =>
                    {
                        ImageState::Updating(image.clone(), tag)
                    }
                    _ => ImageState::Loading(tag),
                }
            }
        };

        self.prefetch_file_neighbors(state);
        view
    }

    pub fn on_image_loaded(
        &mut self,
        result: ImageLoadResult,
        state: &AppState,
    ) -> Option<ImageState> {
        match result.image {
            Ok(image) => {
                let shared_image = Rc::new(RefCell::new(image));
                self.image_cache
                    .put(result.tag.clone(), shared_image.clone());

                if let ImageState::Loading(ref tag) | ImageState::Updating(_, ref tag) = state.image
                    && *tag == result.tag
                {
                    self.prefetch_view_variants(shared_image.clone(), state);
                    Some(ImageState::Ready(shared_image.clone()))
                } else {
                    None
                }
            }
            Err(error) => {
                if let ImageState::Loading(ref tag) | ImageState::Updating(_, ref tag) = state.image
                    && *tag == result.tag
                {
                    Some(ImageState::Failed(error))
                } else {
                    None
                }
            }
        }
    }

    fn prefetch_file_neighbors(&mut self, state: &AppState) {
        let range = match self.last_motion {
            Some(Motion::Navigate(offset)) => match offset.signum() {
                -1 => -PREFETCH_DEPTH_PRIMARY..=PREFETCH_DEPTH_SECONDARY,
                0 | 1 => -PREFETCH_DEPTH_SECONDARY..=PREFETCH_DEPTH_PRIMARY,
                _ => -PREFETCH_DEPTH_SECONDARY..=PREFETCH_DEPTH_SECONDARY,
            },
            _ => -PREFETCH_DEPTH_SECONDARY..=PREFETCH_DEPTH_SECONDARY,
        };

        let decode_ctx = state.decode_mode_context();
        let mut viewport = state.viewport.clone();
        viewport.on_navigate();
        let decode_mode = viewport.get_decode_mode(&decode_ctx);
        for step in range {
            if let Some(path) = state.gallery.peek_at_offset(step).map(Path::to_path_buf) {
                self.prefetch(&path, &decode_mode);
            }
        }
    }

    fn prefetch_view_variants(&mut self, image: SharedImage, state: &AppState) {
        let Some(path) = state.gallery.current().map(Path::to_path_buf) else {
            return;
        };

        let update_ctx = state.view_update_context(image.borrow().dimensions());
        let decode_ctx = state.decode_mode_context();

        let motions = [
            Motion::Zoom(ZoomDirection::In),
            Motion::Zoom(ZoomDirection::Out),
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

            let mut view = state.viewport.clone();
            for _ in range {
                match motion {
                    Motion::Zoom(direction) => view.update_zoom(direction, &update_ctx),
                    Motion::Pan(direction) => view.pan(direction, &update_ctx),
                    _ => {}
                }
                self.prefetch(&path, &view.get_decode_mode(&decode_ctx));
            }
        }
    }

    fn prefetch(&mut self, path: &Path, decode_mode: &DecodeMode) {
        if let Ok(tag) = ImageTag::from_path(path, decode_mode)
            && !self.image_cache.contains(&tag)
        {
            self.image_loader
                .request(&tag, Priority::Prefetch, path, decode_mode);
        }
    }
}
