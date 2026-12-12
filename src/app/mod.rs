mod clipboard_controller;
mod image_controller;
mod state;

pub use clipboard_controller::ClipboardError;
pub use state::AppState;

use crate::AppError;
use crate::events::{Event, OverlayInteraction, ViewerInteraction};
use crate::fs_ops::{is_valid_filename, rename_noreplace};
use crate::fs_watcher::FilesystemEvent;
use crate::geometry::{Position, Size};
use crate::image_loader::{ImageLoadResult, ImageLoader};
use crate::overlay::OverlayKind;
use crate::ui::{MouseArea, PointerState, RenderResult, WidgetId};
use clipboard_controller::ClipboardController;
use image_controller::{ImageController, Motion};
use std::fs;
use std::path::Path;
use tui_input::InputRequest;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppAction {
    None,
    Redraw,
    Quit,
    Suspend,
    Continue,
}

impl AppAction {
    pub fn merge(self, other: AppAction) -> Self {
        use AppAction::*;
        match (self, other) {
            (Quit, _) | (_, Quit) => Quit,
            (Suspend, _) | (_, Suspend) => Suspend,
            (Continue, _) | (_, Continue) => Continue,
            (Redraw, _) | (_, Redraw) => Redraw,
            (None, None) => None,
        }
    }
}

pub struct App {
    state: AppState,
    image_controller: ImageController,
    clipboard_controller: ClipboardController,
    mouse_areas: Vec<MouseArea>,
}

impl App {
    pub fn new(image_loader: ImageLoader, path: &Path, font_size: Size) -> Result<Self, AppError> {
        Ok(Self {
            state: AppState::new(path, font_size)?,
            image_controller: ImageController::new(image_loader),
            clipboard_controller: ClipboardController::new()?,
            mouse_areas: Vec::default(),
        })
    }

    pub fn state(&self) -> &AppState {
        &self.state
    }

    pub fn mouse_areas(&self) -> &Vec<MouseArea> {
        &self.mouse_areas
    }

    pub fn update(&mut self, event: Event) -> AppAction {
        match event {
            Event::RenderResult(render_result) => self.on_render_result(render_result),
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

    fn on_render_result(&mut self, render_result: RenderResult) -> AppAction {
        let mut action = AppAction::None;

        if self.state.image_area_cells != render_result.image_area_cells {
            self.state.image_area_cells = render_result.image_area_cells;
            action = action.merge(self.update_image(None));
        }

        self.mouse_areas = render_result.mouse_areas;

        if render_result.advance_overlay_phase {
            self.state.advance_overlay_phase();
        }

        if render_result.advance_toast_phase {
            self.state.advance_toast_phase();
        }

        if render_result.redraw_required {
            action = action.merge(AppAction::Redraw);
        }

        action
    }

    fn on_pointer_state_update(&mut self, pointer_state: PointerState) -> AppAction {
        let mut action = AppAction::None;

        let prev = self.state.pointer_state;
        let next = pointer_state;
        self.state.pointer_state = pointer_state;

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
        let interaction = match widget_id {
            WidgetId::HelpClose => OverlayInteraction::Close,
            WidgetId::DeleteCancel => OverlayInteraction::Close,
            WidgetId::DeleteConfirm => OverlayInteraction::Confirm,
            WidgetId::RenameCancel => OverlayInteraction::Close,
            WidgetId::RenameConfirm => OverlayInteraction::Confirm,
            _ => return AppAction::None,
        };

        self.on_overlay_interaction(interaction)
    }

    fn on_pointer_drag(
        &mut self,
        widget_id: &WidgetId,
        from: &Position,
        to: &Position,
    ) -> AppAction {
        match widget_id {
            WidgetId::Image => {
                let dx = -i32::try_from(
                    (i64::from(to.x) - i64::from(from.x)) * i64::from(self.state.font_size.w),
                )
                .unwrap_or(0);
                let dy = -i32::try_from(
                    (i64::from(to.y) - i64::from(from.y)) * i64::from(self.state.font_size.h),
                )
                .unwrap_or(0);

                if self.state.pan_by(dx, dy) {
                    return self.update_image(None);
                }
                AppAction::None
            }
            _ => AppAction::None,
        }
    }

    fn on_viewer_interaction(&mut self, interaction: ViewerInteraction) -> AppAction {
        match interaction {
            ViewerInteraction::Quit => AppAction::Quit,
            ViewerInteraction::Navigate(offset) => {
                self.state.navigate(offset);
                self.update_image(Some(Motion::Navigate(offset)))
            }
            ViewerInteraction::CycleZoomMode => {
                self.state.cycle_zoom_mode();
                self.update_image(None)
            }
            ViewerInteraction::TogglePreserveZoom => {
                self.state.toggle_preserve_zoom();
                AppAction::Redraw
            }
            ViewerInteraction::Zoom(direction) => {
                if self.state.zoom(direction) {
                    return self.update_image(Some(Motion::Zoom(direction)));
                }
                AppAction::None
            }
            ViewerInteraction::Pan(direction) => {
                if self.state.pan(direction) {
                    return self.update_image(Some(Motion::Pan(direction)));
                }
                AppAction::None
            }
            ViewerInteraction::Help => {
                self.state.open_help();
                AppAction::Redraw
            }
            ViewerInteraction::Delete => {
                self.state.open_delete();
                AppAction::Redraw
            }
            ViewerInteraction::Rename => {
                self.state.open_rename();
                AppAction::Redraw
            }

            ViewerInteraction::CopyPath => {
                match self.clipboard_controller.copy_path(&self.state) {
                    Ok(true) => self.state.show_info("Path copied"),
                    Ok(false) => {}
                    Err(error) => self
                        .state
                        .show_error(&format!("Failed to copy path: {}", error)),
                };
                AppAction::Redraw
            }
            ViewerInteraction::CopyPixels => {
                match self.clipboard_controller.copy_image(&self.state) {
                    Ok(true) => self.state.show_info("Image copied"),
                    Ok(false) => {}
                    Err(error) => self
                        .state
                        .show_error(&format!("Failed to copy image: {}", error)),
                };
                AppAction::Redraw
            }
            ViewerInteraction::Suspend => AppAction::Suspend,
        }
    }

    fn on_overlay_interaction(&mut self, interaction: OverlayInteraction) -> AppAction {
        let Some(overlay) = self.state.overlay.clone() else {
            return AppAction::None;
        };

        match (overlay.kind, interaction) {
            (_, OverlayInteraction::Close) => {
                self.state.close_overlay();
                AppAction::Redraw
            }
            (OverlayKind::Help, OverlayInteraction::Confirm) => {
                self.state.close_overlay();
                AppAction::Redraw
            }
            (OverlayKind::Delete(path), OverlayInteraction::Confirm) => {
                match fs::remove_file(&path) {
                    Ok(()) => {
                        self.state.gallery.update(&[&path]);
                        self.update_image(None);
                    }
                    Err(error) => self.state.show_error(&format!(
                        "Failed to delete `{}`: {}",
                        path.to_string_lossy(),
                        error
                    )),
                }

                self.state.close_overlay();
                AppAction::Redraw
            }
            (OverlayKind::Rename(source, input), OverlayInteraction::Confirm) => {
                let filename = input.to_string();
                if !is_valid_filename(&filename) {
                    self.state.show_error("Invalid target name");
                    return AppAction::Redraw;
                }

                let dest = self.state.gallery.directory().join(filename);
                match rename_noreplace(&source, &dest) {
                    Ok(()) => {
                        self.state.apply_rename(&source, &dest);
                    }
                    Err(error) => {
                        self.state.show_error(&format!(
                            "Failed to rename `{}`: {}",
                            source.to_string_lossy(),
                            error
                        ));
                    }
                }

                AppAction::Redraw
            }
        }
    }

    fn on_input_request(&mut self, input_request: InputRequest) -> AppAction {
        if self.state.handle_input_request(input_request) {
            return AppAction::Redraw;
        }
        AppAction::None
    }

    fn on_terminal_resize(&mut self) -> AppAction {
        AppAction::Redraw
    }

    fn on_image_loaded(&mut self, result: ImageLoadResult) -> AppAction {
        match self.image_controller.on_image_loaded(result, &self.state) {
            Some(image) => {
                self.state.image = image;
                AppAction::Redraw
            }
            None => AppAction::None,
        }
    }

    fn on_filesystem_change(&mut self, event: FilesystemEvent) -> AppAction {
        match event {
            FilesystemEvent::Changed(paths) => {
                let path_refs: Vec<&Path> = paths.iter().map(|p| p.as_path()).collect();
                self.state.gallery.update(&path_refs);
            }
            FilesystemEvent::Rescan => {
                if let Err(error) = self.state.gallery.rescan() {
                    self.state.show_error(&format!("{error}"));
                }
            }
        }
        self.update_image(None)
    }

    fn on_toast_expired(&mut self) -> AppAction {
        self.state.close_toast();
        AppAction::Redraw
    }

    fn on_tick(&mut self) -> AppAction {
        AppAction::Redraw
    }

    fn update_image(&mut self, cause: Option<Motion>) -> AppAction {
        self.state.image = self.image_controller.update_images(&self.state, cause);
        AppAction::Redraw
    }
}
