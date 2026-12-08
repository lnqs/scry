use crate::AppError;
use crate::clipboard::Clipboard;
use crate::events::Event;
use crate::fs_ops::{is_valid_filename, parse_filename, rename_noreplace};
use crate::fs_watcher::FilesystemEvent;
use crate::gallery::Gallery;
use crate::geometry::{Position, Size};
use crate::image::{DecodeMode, ImageError, ImageTag};
use crate::image_cache::{ImageCache, SharedImage};
use crate::image_loader::{ImageLoadResult, ImageLoader, Priority};
use crate::keybindings::{OverlayInteraction, ViewerInteraction};
use crate::overlay::{Overlay, OverlayKind, OverlayPhase, Toast, ToastKind};
use crate::ui::effects::Effects;
use crate::ui::{PointerState, UiState, WidgetId};
use crate::view::{DecodeModeContext, PanDirection, ViewState, ViewUpdateContext, ZoomDirection};
use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::rc::Rc;
use tui_input::{Input, InputRequest};

const PREFETCH_DEPTH_PRIMARY: isize = 5;
const PREFETCH_DEPTH_SECONDARY: isize = 2;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum AppAction {
    None,
    Redraw,
    Quit,
    Suspend,
    Continue,
}

impl AppAction {
    pub fn merge(self, other: AppAction) -> Self {
        self.max(other)
    }
}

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
    pointer_state: PointerState,
    font_size: Size,
    last_motion: Option<Motion>,
    overlay: Option<Overlay>,
    toast: Option<Toast>,
    clipboard: Clipboard,
    effects: Effects,
}

impl AppState {
    pub fn new(image_loader: ImageLoader, path: &Path, font_size: Size) -> Result<Self, AppError> {
        Ok(Self {
            image_loader,
            gallery: Gallery::new(path)?,
            image_cache: ImageCache::new(),
            image: ImageView::Empty,
            view_state: ViewState::new(),
            ui_state: UiState::default(),
            pointer_state: PointerState::default(),
            font_size,
            last_motion: None,
            overlay: None,
            toast: None,
            clipboard: Clipboard::new()?,
            effects: Effects::new(),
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

    pub fn overlay(&self) -> &Option<Overlay> {
        &self.overlay
    }

    pub fn toast(&self) -> &Option<Toast> {
        &self.toast
    }

    pub fn ui_state(&self) -> &UiState {
        &self.ui_state
    }

    pub fn pointer_state(&self) -> &PointerState {
        &self.pointer_state
    }

    pub fn effects(&self) -> &Effects {
        &self.effects
    }

    pub fn effects_mut(&mut self) -> &mut Effects {
        &mut self.effects
    }

    pub fn advance_toast_phase(&mut self) {
        if let Some(toast) = self.toast.as_mut() {
            match toast.phase() {
                OverlayPhase::Opening => toast.update_phase(OverlayPhase::Open),
                OverlayPhase::Open => toast.update_phase(OverlayPhase::Closing),
                OverlayPhase::Closing => self.toast = None,
            }
        }
    }

    pub fn advance_overlay_phase(&mut self) {
        if let Some(overlay) = self.overlay.as_mut() {
            match overlay.phase() {
                OverlayPhase::Opening => overlay.update_phase(OverlayPhase::Open),
                OverlayPhase::Open => overlay.update_phase(OverlayPhase::Closing),
                OverlayPhase::Closing => self.overlay = None,
            }
        }
    }

    pub fn update(&mut self, event: Event) -> AppAction {
        match event {
            Event::UiState(ui_state) => self.on_ui_state_update(ui_state),
            Event::PointerState(pointer_state) => self.on_pointer_state_update(pointer_state),
            Event::ViewerInteraction(interaction) => self.on_viewer_interaction(interaction),
            Event::OverlayInteraction(interaction) => self.on_overlay_interaction(interaction),
            Event::InputRequest(input_request) => self.on_input_request(input_request),
            Event::TerminalResize => self.on_terminal_resize(),
            Event::ImageLoaded(result) => self.on_image_loaded(*result),
            Event::FilesystemChange(event) => self.on_filesystem_change(event),
            Event::ToastExpired => self.on_toast_expired(),
            Event::Tick => self.on_tick(),
            Event::None => AppAction::None,
        }
    }

    fn on_ui_state_update(&mut self, ui_state: UiState) -> AppAction {
        let image_area_cells_changed =
            self.ui_state.image_area_cells() != ui_state.image_area_cells();

        self.ui_state = ui_state;

        if image_area_cells_changed || self.ui_state.redraw_required() {
            self.update_images();
            return AppAction::Redraw;
        }

        AppAction::None
    }

    fn on_pointer_state_update(&mut self, pointer_state: PointerState) -> AppAction {
        let mut action = AppAction::None;

        let prev = self.pointer_state;
        let next = pointer_state;
        self.pointer_state = pointer_state;

        let hover_changed = prev.hovered_area() != next.hovered_area();
        let pressed_changed = prev.left_pressed() != next.left_pressed();
        let dragging =
            prev.left_pressed() && next.left_pressed() && prev.position() != next.position();

        if pressed_changed
            && !next.left_pressed()
            && let Some(hovered_area) = next.hovered_area()
        {
            action = action.merge(self.on_pointer_click(hovered_area));
        }

        if dragging && let Some(hovered_area) = next.hovered_area() {
            action =
                action.merge(self.on_pointer_drag(hovered_area, prev.position(), next.position()));
        }

        if hover_changed || pressed_changed {
            action = action.merge(AppAction::Redraw);
        }

        action
    }

    fn on_pointer_click(&mut self, widget_id: &WidgetId) -> AppAction {
        let event = match widget_id {
            WidgetId("help.close") => Event::OverlayInteraction(OverlayInteraction::Close),
            WidgetId("delete.cancel") => Event::OverlayInteraction(OverlayInteraction::Close),
            WidgetId("delete.confirm") => Event::OverlayInteraction(OverlayInteraction::Confirm),
            WidgetId("rename.cancel") => Event::OverlayInteraction(OverlayInteraction::Close),
            WidgetId("rename.confirm") => Event::OverlayInteraction(OverlayInteraction::Confirm),
            WidgetId(_) => Event::None,
        };

        self.update(event)
    }

    fn on_pointer_drag(
        &mut self,
        widget_id: &WidgetId,
        from: &Position,
        to: &Position,
    ) -> AppAction {
        match widget_id {
            WidgetId("image") => {
                if let ImageView::Ready(image) | ImageView::Updating(image, _) = &self.image {
                    let ctx = self.build_view_update_context(image);

                    let dx = -i32::try_from(
                        (i64::from(to.x) - i64::from(from.x)) * i64::from(self.font_size.w),
                    )
                    .unwrap_or(0);
                    let dy = -i32::try_from(
                        (i64::from(to.y) - i64::from(from.y)) * i64::from(self.font_size.h),
                    )
                    .unwrap_or(0);

                    self.view_state.pan_by(dx, dy, &ctx);
                    self.last_motion = None;
                    self.update_images();

                    return AppAction::Redraw;
                };
                AppAction::None
            }
            WidgetId(_) => AppAction::None,
        }
    }

    fn on_viewer_interaction(&mut self, interaction: ViewerInteraction) -> AppAction {
        match interaction {
            ViewerInteraction::Quit => AppAction::Quit,
            ViewerInteraction::Navigate(offset) => {
                self.view_state.on_navigate();
                self.gallery.navigate(offset);
                self.last_motion = Some(Motion::Navigate(offset));
                self.update_images();
                AppAction::Redraw
            }
            ViewerInteraction::CycleZoomMode => {
                self.view_state.cycle_zoom_mode();
                self.last_motion = None;
                self.update_images();
                AppAction::Redraw
            }
            ViewerInteraction::TogglePreserveZoom => {
                self.view_state.toggle_preserve_zoom();
                AppAction::Redraw
            }
            ViewerInteraction::Zoom(direction) => {
                if let ImageView::Ready(ref image) = self.image {
                    let ctx = self.build_view_update_context(image);
                    self.view_state.update_zoom(direction, &ctx);
                    self.last_motion = Some(Motion::Zoom(direction));
                    self.update_images();
                    return AppAction::Redraw;
                }

                AppAction::None
            }
            ViewerInteraction::Pan(direction) => {
                if let ImageView::Ready(ref image) = self.image {
                    let ctx = self.build_view_update_context(image);
                    self.last_motion = Some(Motion::Pan(direction));
                    self.view_state.pan(direction, &ctx);
                    self.update_images();
                    return AppAction::Redraw;
                }

                AppAction::None
            }
            ViewerInteraction::Help => {
                self.overlay = Some(Overlay::new(OverlayKind::Help));
                AppAction::Redraw
            }
            ViewerInteraction::Delete => match self.gallery.current() {
                Some(path) => {
                    self.overlay = Some(Overlay::new(OverlayKind::Delete(path.to_path_buf())));
                    AppAction::Redraw
                }
                None => AppAction::None,
            },
            ViewerInteraction::Rename => {
                match self.gallery.current() {
                    Some(path) => match parse_filename(path) {
                        Ok(filename) => {
                            self.overlay = Some(Overlay::new(OverlayKind::Rename(
                                path.to_path_buf(),
                                Input::new(filename.to_string()),
                            )));
                        }
                        Err(_) => self.toast = Some(Toast::new(ToastKind::Error, "Not a filename")),
                    },
                    None => self.toast = Some(Toast::new(ToastKind::Error, "No file to rename")),
                };

                AppAction::Redraw
            }

            ViewerInteraction::CopyPath => {
                if let Some(path) = self.gallery.current() {
                    self.toast = match self.clipboard.copy_path(path) {
                        Ok(()) => Some(Toast::new(ToastKind::Info, "Path copied")),
                        Err(error) => Some(Toast::new(
                            ToastKind::Error,
                            &format!("Failed to copy path: {}", error),
                        )),
                    };
                    return AppAction::Redraw;
                }

                AppAction::None
            }
            ViewerInteraction::CopyPixels => {
                if let Some(path) = self.gallery.current() {
                    self.toast = match self.clipboard.copy_image(path) {
                        Ok(()) => Some(Toast::new(ToastKind::Info, "Image copied")),
                        Err(error) => Some(Toast::new(
                            ToastKind::Error,
                            &format!("Failed to copy image: {}", error),
                        )),
                    };
                    return AppAction::Redraw;
                }

                AppAction::None
            }
            ViewerInteraction::Suspend => AppAction::Suspend,
        }
    }

    fn on_overlay_interaction(&mut self, interaction: OverlayInteraction) -> AppAction {
        if let Some(overlay) = self.overlay.as_mut() {
            match (overlay.kind(), interaction) {
                (_, OverlayInteraction::Close) => {
                    overlay.update_phase(OverlayPhase::Closing);
                    AppAction::Redraw
                }
                (OverlayKind::Help, OverlayInteraction::Confirm) => {
                    overlay.update_phase(OverlayPhase::Closing);
                    AppAction::Redraw
                }
                (OverlayKind::Delete(path), OverlayInteraction::Confirm) => {
                    match fs::remove_file(path) {
                        Ok(()) => self.gallery.update(vec![path.to_owned()]),
                        Err(error) => {
                            self.toast = Some(Toast::new(
                                ToastKind::Error,
                                &format!(
                                    "Failed to delete `{}`: {}",
                                    path.to_string_lossy(),
                                    error
                                ),
                            ))
                        }
                    }

                    overlay.update_phase(OverlayPhase::Closing);
                    AppAction::Redraw
                }
                (OverlayKind::Rename(source, input), OverlayInteraction::Confirm) => {
                    let filename = input.to_string();
                    if !is_valid_filename(&filename) {
                        self.toast = Some(Toast::new(ToastKind::Error, "Invalid target name"));
                        return AppAction::Redraw;
                    }

                    let dest = self.gallery.directory().join(filename);
                    if *source == dest {
                        overlay.update_phase(OverlayPhase::Closing);
                        return AppAction::Redraw;
                    }

                    match rename_noreplace(source, &dest) {
                        Ok(()) => {
                            self.gallery
                                .update(vec![source.to_path_buf(), dest.clone()]);
                            self.gallery.select_by_path(&dest);
                            overlay.update_phase(OverlayPhase::Closing);
                        }
                        Err(error) => {
                            self.toast = Some(Toast::new(
                                ToastKind::Error,
                                &format!(
                                    "Failed to rename `{}`: {}",
                                    source.to_string_lossy(),
                                    error
                                ),
                            ));
                        }
                    }

                    AppAction::Redraw
                }
            }
        } else {
            AppAction::None
        }
    }

    fn on_input_request(&mut self, input_request: InputRequest) -> AppAction {
        if let Some(overlay) = self.overlay.as_mut() {
            match overlay.kind_mut() {
                OverlayKind::Rename(_, input) => {
                    input.handle(input_request);
                    AppAction::Redraw
                }
                _ => AppAction::None,
            }
        } else {
            AppAction::None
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

                if let ImageView::Loading(ref tag) | ImageView::Updating(_, ref tag) = self.image
                    && *tag == result.tag
                {
                    self.image = ImageView::Ready(shared_image.clone());
                    self.prefetch_view_variants();
                    return AppAction::Redraw;
                }
            }
            Err(error) => {
                if let ImageView::Loading(ref tag) | ImageView::Updating(_, ref tag) = self.image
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

    fn on_toast_expired(&mut self) -> AppAction {
        if let Some(toast) = self.toast.as_mut() {
            toast.update_phase(OverlayPhase::Closing);
            return AppAction::Redraw;
        }

        AppAction::None
    }

    fn on_tick(&mut self) -> AppAction {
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

                match &self.image {
                    ImageView::Ready(image) | ImageView::Updating(image, _)
                        if image.borrow().tag().path() == tag.path() =>
                    {
                        self.image = ImageView::Updating(image.clone(), tag);
                    }
                    _ => self.image = ImageView::Loading(tag),
                }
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
