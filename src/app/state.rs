use crate::AppError;
use crate::fs_ops::parse_filename;
use crate::gallery::Gallery;
use crate::geometry::Size;
use crate::image::{ImageError, ImageTag};
use crate::image_cache::SharedImage;
use crate::overlay::{Overlay, OverlayKind, OverlayPhase, Toast, ToastKind};
use crate::ui::PointerState;
use crate::view::{DecodeModeContext, PanDirection, ViewState, ViewUpdateContext, ZoomDirection};
use std::path::Path;
use tui_input::{Input, InputRequest};

#[derive(Debug)]
pub enum ImageView {
    Empty,
    Loading(ImageTag),
    Ready(SharedImage),
    Updating(SharedImage, ImageTag),
    Failed(ImageError),
}

impl ImageView {
    pub fn is_loading(&self) -> bool {
        matches!(self, ImageView::Loading(..))
    }
}

pub struct AppState {
    pub gallery: Gallery,
    pub image: ImageView,
    pub view_state: ViewState,
    pub image_area_cells: Size,
    pub pointer_state: PointerState,
    pub font_size: Size,
    pub overlay: Option<Overlay>,
    pub toast: Option<Toast>,
}

impl AppState {
    pub fn new(path: &Path, font_size: Size) -> Result<Self, AppError> {
        Ok(Self {
            gallery: Gallery::new(path)?,
            image: ImageView::Empty,
            view_state: ViewState::new(),
            image_area_cells: Size::default(),
            pointer_state: PointerState::default(),
            font_size,
            overlay: None,
            toast: None,
        })
    }

    pub fn view_update_context(&self, image_px: Size) -> ViewUpdateContext {
        ViewUpdateContext {
            image_px,
            area_cells: self.image_area_cells,
            font_size: self.font_size,
        }
    }

    pub fn decode_mode_context(&self) -> DecodeModeContext {
        DecodeModeContext {
            area_cells: self.image_area_cells,
            font_size: self.font_size,
        }
    }

    pub fn open_help(&mut self) {
        self.overlay = Some(Overlay::new(OverlayKind::Help));
    }

    pub fn open_delete(&mut self) {
        if let Some(path) = self.gallery.current() {
            self.overlay = Some(Overlay::new(OverlayKind::Delete(path.to_path_buf())));
        };
    }

    pub fn open_rename(&mut self) {
        match self.gallery.current() {
            Some(path) => match parse_filename(path) {
                Ok(filename) => {
                    self.overlay = Some(Overlay::new(OverlayKind::Rename(
                        path.to_path_buf(),
                        Input::new(filename.to_string()),
                    )));
                }
                Err(_) => self.show_error("Not a filename"),
            },
            None => self.show_error("No file to rename"),
        };
    }

    pub fn show_info(&mut self, message: &str) {
        self.toast = Some(Toast::new(ToastKind::Info, message));
    }

    pub fn show_error(&mut self, message: &str) {
        self.toast = Some(Toast::new(ToastKind::Error, message));
    }

    pub fn close_overlay(&mut self) {
        if let Some(overlay) = self.overlay.as_mut() {
            overlay.phase = OverlayPhase::Closing;
        }
    }

    pub fn close_toast(&mut self) {
        if let Some(toast) = self.toast.as_mut() {
            toast.phase = OverlayPhase::Closing;
        }
    }

    pub fn advance_toast_phase(&mut self) {
        if let Some(toast) = self.toast.as_mut() {
            match toast.phase {
                OverlayPhase::Opening => toast.phase = OverlayPhase::Open,
                OverlayPhase::Open => toast.phase = OverlayPhase::Closing,
                OverlayPhase::Closing => self.toast = None,
            }
        }
    }

    pub fn advance_overlay_phase(&mut self) {
        if let Some(overlay) = self.overlay.as_mut() {
            match overlay.phase {
                OverlayPhase::Opening => overlay.phase = OverlayPhase::Open,
                OverlayPhase::Open => overlay.phase = OverlayPhase::Closing,
                OverlayPhase::Closing => self.overlay = None,
            }
        }
    }

    pub fn navigate(&mut self, offset: isize) {
        self.view_state.on_navigate();
        self.gallery.navigate(offset);
    }

    pub fn cycle_zoom_mode(&mut self) {
        self.view_state.cycle_zoom_mode();
    }

    pub fn toggle_preserve_zoom(&mut self) {
        self.view_state.toggle_preserve_zoom();
    }

    pub fn zoom(&mut self, direction: ZoomDirection) -> bool {
        if let ImageView::Ready(ref image) = self.image {
            let ctx = self.view_update_context(image.borrow().dimensions());
            self.view_state.update_zoom(direction, &ctx);
            return true;
        }
        false
    }

    pub fn pan(&mut self, direction: PanDirection) -> bool {
        if let ImageView::Ready(ref image) = self.image {
            let ctx = self.view_update_context(image.borrow().dimensions());
            self.view_state.pan(direction, &ctx);
            return true;
        }
        false
    }

    pub fn pan_by(&mut self, dx: i32, dy: i32) -> bool {
        if let ImageView::Ready(image) | ImageView::Updating(image, _) = &self.image {
            let ctx = self.view_update_context(image.borrow().dimensions());
            self.view_state.pan_by(dx, dy, &ctx);
            return true;
        };
        false
    }

    pub fn handle_input_request(&mut self, input_request: InputRequest) -> bool {
        if let Some(overlay) = self.overlay.as_mut() {
            match overlay.kind {
                OverlayKind::Rename(_, ref mut input) => {
                    input.handle(input_request);
                    return true;
                }
                _ => return false,
            }
        }
        false
    }

    pub fn apply_rename(&mut self, source: &Path, dest: &Path) {
        self.gallery.update(&[source, dest]);
        self.gallery.select_by_path(dest);
        self.close_overlay();
    }
}
