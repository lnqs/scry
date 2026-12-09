use crate::app::AppState;
use crate::app::ImageView;
use crate::image::{DecodeMode, ImageTag};
use crate::image_cache::ImageCache;
use crate::image_cache::SharedImage;
use crate::image_loader::ImageLoadResult;
use crate::image_loader::{ImageLoader, Priority};
use crate::view::{PanDirection, ZoomDirection};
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

    pub fn update_images(&mut self, state: &AppState, cause: Option<Motion>) -> ImageView {
        if cause.is_some() {
            self.last_motion = cause;
        }
        self.image_loader.clear_queue();

        let Some(path) = state.gallery.current().map(Path::to_path_buf) else {
            return ImageView::Empty;
        };

        let ctx = state.decode_mode_context();
        let decode_mode = state.view_state.get_decode_mode(&ctx);
        let tag = match ImageTag::from_path(&path, &decode_mode) {
            Ok(tag) => tag,
            Err(error) => {
                return ImageView::Failed(error);
            }
        };

        let view = match self.image_cache.get(&tag) {
            Some(image) => {
                self.prefetch_view_variants(image.clone(), state);
                ImageView::Ready(image.clone())
            }
            None => {
                self.image_loader
                    .request(&tag, Priority::Foreground, &path, &decode_mode);

                match state.image {
                    ImageView::Ready(ref image) | ImageView::Updating(ref image, _)
                        if image.borrow().tag().path() == tag.path() =>
                    {
                        ImageView::Updating(image.clone(), tag)
                    }
                    _ => ImageView::Loading(tag),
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
    ) -> Option<ImageView> {
        match result.image {
            Ok(image) => {
                let shared_image = Rc::new(RefCell::new(image));
                self.image_cache
                    .put(result.tag.clone(), shared_image.clone());

                if let ImageView::Loading(ref tag) | ImageView::Updating(_, ref tag) = state.image
                    && *tag == result.tag
                {
                    self.prefetch_view_variants(shared_image.clone(), state);
                    Some(ImageView::Ready(shared_image.clone()))
                } else {
                    None
                }
            }
            Err(error) => {
                if let ImageView::Loading(ref tag) | ImageView::Updating(_, ref tag) = state.image
                    && *tag == result.tag
                {
                    Some(ImageView::Failed(error))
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
        let mut view_state = state.view_state.clone();
        view_state.on_navigate();
        let decode_mode = view_state.get_decode_mode(&decode_ctx);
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

            let mut view = state.view_state.clone();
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
