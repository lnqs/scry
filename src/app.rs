use crate::events::Event;
use crate::fs_watcher::FilesystemEvent;
use crate::gallery::{Gallery, GalleryError};
use crate::geometry::Size;
use crate::image::{DecodeMode, ImageError, ImageTag};
use crate::image_cache::{ImageCache, SharedImage};
use crate::image_loader::{ImageLoadResult, ImageLoader, Priority};
use crate::keybindings::Interaction;
use crate::ui::UiState;
use crate::view::{DecodeModeContext, PanDirection, ViewState, ViewUpdateContext, ZoomDirection};
use std::cell::RefCell;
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
    Loading(ImageTag),
    Ready(SharedImage),
    Failed(ImageError),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Motion {
    Navigate(isize),
    Zoom(ZoomDirection),
    Pan(PanDirection),
}

pub struct AppState {
    image_loader: ImageLoader,
    gallery: Gallery,
    image_cache: ImageCache,
    image: ImageView,
    view_state: ViewState,
    ui_state: UiState,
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
            image: ImageView::Empty,
            view_state: ViewState::new(),
            ui_state: UiState::default(),
            font_size,
            last_motion: None,
        })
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

    pub fn update(&mut self, event: Event) -> AppAction {
        match event {
            Event::UiState(ui_state) => self.on_ui_state_update(ui_state),
            Event::Interaction(interaction) => self.on_interaction(interaction),
            Event::TerminalResize => self.on_terminal_resize(),
            Event::ImageLoaded(result) => self.on_image_loaded(result),
            Event::FilesystemChange(event) => self.on_filesystem_change(event),
            Event::None => AppAction::None,
        }
    }

    fn on_ui_state_update(&mut self, ui_state: UiState) -> AppAction {
        if self.ui_state != ui_state {
            self.ui_state = ui_state;
            self.update_images();
            return AppAction::Redraw;
        }
        AppAction::None
    }

    fn on_interaction(&mut self, interaction: Interaction) -> AppAction {
        match interaction {
            Interaction::Quit => AppAction::Quit,
            Interaction::Navigate(offset) => {
                self.view_state.on_navigate();
                self.gallery.navigate(offset);
                self.last_motion = Some(Motion::Navigate(offset));
                self.update_images();
                AppAction::Redraw
            }
            Interaction::CycleZoomMode => {
                self.view_state.cycle_zoom_mode();
                self.last_motion = None;
                self.update_images();
                AppAction::Redraw
            }
            Interaction::TogglePreserveZoom => {
                self.view_state.toggle_preserve_zoom();
                AppAction::Redraw
            }
            Interaction::Zoom(direction) => {
                if let ImageView::Ready(ref image) = self.image {
                    let ctx = self.build_view_update_context(image);
                    self.view_state.update_zoom(direction, &ctx);
                    self.last_motion = Some(Motion::Zoom(direction));
                    self.update_images();
                    return AppAction::Redraw;
                }

                AppAction::None
            }
            Interaction::Pan(direction) => {
                if let ImageView::Ready(ref image) = self.image {
                    let ctx = self.build_view_update_context(image);
                    self.last_motion = Some(Motion::Pan(direction));
                    self.view_state.pan(direction, &ctx);
                    self.update_images();
                    return AppAction::Redraw;
                }

                AppAction::None
            }
        }
    }

    fn on_terminal_resize(&mut self) -> AppAction {
        AppAction::Redraw
    }

    fn on_image_loaded(&mut self, result: ImageLoadResult) -> AppAction {
        match result.image {
            Ok(image) => {
                let shared_image = Rc::new(RefCell::new(image));
                self.image_cache
                    .put(result.tag.clone(), shared_image.clone());

                if let ImageView::Loading(ref tag) = self.image
                    && *tag == result.tag
                {
                    self.image = ImageView::Ready(shared_image.clone());
                    self.prefetch_view_variants();
                    return AppAction::Redraw;
                }
            }
            Err(error) => {
                if let ImageView::Loading(ref tag) = self.image
                    && *tag == result.tag
                {
                    self.image = ImageView::Failed(error);
                    return AppAction::Redraw;
                }
            }
        };

        AppAction::None
    }

    fn on_filesystem_change(&mut self, event: FilesystemEvent) -> AppAction {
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

    fn update_images(&mut self) {
        self.image_loader.clear_queue();

        let Some(path) = self.gallery().current().map(Path::to_path_buf) else {
            self.image = ImageView::Empty;
            return;
        };

        let ctx = self.build_decode_mode_context();
        let decode_mode = self.view_state.get_decode_mode(&ctx);
        let tag = match ImageTag::from_path(&path, &decode_mode) {
            Ok(tag) => tag,
            Err(error) => {
                self.image = ImageView::Failed(error);
                return;
            }
        };

        match self.image_cache.get(&tag) {
            Some(image) => self.image = ImageView::Ready(image.clone()),
            None => {
                self.image_loader
                    .request(&tag, Priority::Foreground, &path, &decode_mode);
                self.image = ImageView::Loading(tag)
            }
        };

        self.prefetch_file_neighbors();
        self.prefetch_view_variants();
    }

    fn prefetch_file_neighbors(&mut self) {
        let range = match self.last_motion {
            Some(Motion::Navigate(offset)) => match offset.signum() {
                -1 => -PREFETCH_DEPTH_PRIMARY..=PREFETCH_DEPTH_SECONDARY,
                0 | 1 => -PREFETCH_DEPTH_SECONDARY..=PREFETCH_DEPTH_PRIMARY,
                _ => -PREFETCH_DEPTH_SECONDARY..=PREFETCH_DEPTH_SECONDARY,
            },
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

            let mut view = self.view_state.clone();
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

    fn build_view_update_context(&self, image: &SharedImage) -> ViewUpdateContext {
        ViewUpdateContext {
            image_px: image.borrow().dimensions(),
            area_cells: self.ui_state.image_area_cells(),
            font_size: self.font_size,
        }
    }

    fn build_decode_mode_context(&self) -> DecodeModeContext {
        DecodeModeContext {
            area_cells: self.ui_state.image_area_cells(),
            font_size: self.font_size,
        }
    }
}
