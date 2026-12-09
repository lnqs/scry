mod button;
mod checker_block;
mod confirm_delete_dialog;
pub mod effects;
mod help_dialog;
mod image_pane;
mod overlay;
mod rename_dialog;
mod status_bar;
mod text_input;
mod theme;
mod toaster;
pub mod widget_id;

use crate::Effects;
use crate::app::AppState;
use crate::geometry::{Position, Rect, Size};
use crate::overlay::OverlayKind;
use crate::ui::checker_block::CheckerBlock;
use crate::ui::confirm_delete_dialog::ConfirmDeleteDialog;
use crate::ui::help_dialog::HelpDialog;
use crate::ui::image_pane::{ImagePane, ImagePaneMode};
use crate::ui::rename_dialog::RenameDialog;
use crate::ui::status_bar::StatusBar;
use crate::ui::theme::Theme;
use crate::ui::toaster::Toaster;
pub use crate::ui::widget_id::WidgetId;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect as RatatuiRect, Size as RatatuiSize};
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum UiError {
    #[error(transparent)]
    IntegerConversion(#[from] std::num::TryFromIntError),
}

// TODO: Should we move this somewhere else?
#[derive(Debug, Clone)]
pub struct MouseArea {
    id: WidgetId,
    area: Rect,
}

impl MouseArea {
    pub fn new(id: WidgetId, area: Rect) -> Self {
        Self { id, area }
    }

    pub fn id(&self) -> &WidgetId {
        &self.id
    }

    pub fn contains(&self, position: &Position) -> bool {
        self.area.contains(position)
    }
}

#[derive(Debug, Clone, Default)]
pub struct RenderResult {
    pub image_area_cells: Size,
    pub mouse_areas: Vec<MouseArea>,
    pub redraw_required: bool,
    pub advance_overlay_phase: bool,
    pub advance_toast_phase: bool,
}

impl RenderResult {
    pub fn from_terminal_size(size: Size) -> Result<Self, UiError> {
        let layout = calculate_root_layout(RatatuiSize::try_from(size)?.into(), false);

        Ok(Self {
            image_area_cells: layout.image.as_size().into(),
            mouse_areas: Vec::new(),
            redraw_required: false,
            advance_overlay_phase: false,
            advance_toast_phase: false,
        })
    }

    fn push_mouse_area(&mut self, mouse_area: MouseArea) {
        self.mouse_areas.push(mouse_area);
    }
}

// TODO: Should we move this somewhere else?
#[derive(Debug, Clone, Copy, Default)]
pub struct PointerState {
    position: Position,
    left_pressed: bool,
    hovered_area: Option<WidgetId>,
}

impl PointerState {
    pub fn new(position: Position, left_pressed: bool, hovered_area: Option<WidgetId>) -> Self {
        Self {
            position,
            left_pressed,
            hovered_area,
        }
    }

    pub fn position(&self) -> &Position {
        &self.position
    }

    pub fn left_pressed(&self) -> bool {
        self.left_pressed
    }

    pub fn hovered_area(&self) -> &Option<WidgetId> {
        &self.hovered_area
    }
}

#[derive(Debug, Clone)]
struct AppLayout {
    image: RatatuiRect,
    toaster: RatatuiRect,
    status_bar: RatatuiRect,
}

fn calculate_root_layout(area: RatatuiRect, toast_visible: bool) -> AppLayout {
    let toaster_height = if toast_visible { 3 } else { 0 };
    let layout = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(toaster_height),
        Constraint::Length(1),
    ])
    .split(area);
    AppLayout {
        image: layout[0],
        toaster: layout[1],
        status_bar: layout[2],
    }
}

pub fn render(
    state: &AppState,
    effects: &mut Effects,
    frame: &mut Frame<'_>,
    delta: Duration,
) -> RenderResult {
    let theme = Theme::new();
    let layout = calculate_root_layout(frame.area(), state.toast.is_some());

    let mut render_result = RenderResult {
        image_area_cells: layout.image.as_size().into(),
        ..RenderResult::default()
    };

    let checker_block = CheckerBlock::new(theme);
    frame.render_widget(checker_block, frame.area());

    let status_bar = StatusBar::new(
        theme,
        state.overlay.is_some(),
        state.gallery.current(),
        &state.image,
        &state.view_state,
        (state.gallery.index(), state.gallery.len()),
    );
    frame.render_widget(status_bar, layout.status_bar);

    if let Some(ref toast) = state.toast {
        let toaster = Toaster::new(theme, toast);
        let advance = effects.render_toast(toaster, delta, frame, layout.toaster);
        if advance {
            render_result.advance_toast_phase = true;
            render_result.redraw_required = true;
        }
    }

    let image_mode = match state.overlay {
        None => ImagePaneMode::Full,
        Some(..) => ImagePaneMode::Background,
    };
    let image_pane = ImagePane::new(theme, &state.image, image_mode);
    image_pane.register_mouse_area(&mut render_result, layout.image);
    frame.render_widget(image_pane, layout.image);

    if let Some(ref overlay) = state.overlay {
        match overlay.kind {
            OverlayKind::Help => {
                let help_dialog = HelpDialog::new(theme, state.pointer_state);
                help_dialog.register_mouse_areas(&mut render_result, layout.image);
                let advance =
                    effects.render_overlay(help_dialog, overlay.phase, delta, frame, layout.image);
                if advance {
                    render_result.advance_overlay_phase = true;
                    render_result.redraw_required = true;
                }
            }
            OverlayKind::Delete(ref path) => {
                let confirm_dialog = ConfirmDeleteDialog::new(theme, path, state.pointer_state);
                confirm_dialog.register_mouse_areas(&mut render_result, layout.image);
                let advance = effects.render_overlay(
                    confirm_dialog,
                    overlay.phase,
                    delta,
                    frame,
                    layout.image,
                );
                if advance {
                    render_result.advance_overlay_phase = true;
                    render_result.redraw_required = true;
                }
            }
            OverlayKind::Rename(_, ref input) => {
                let rename_dialog = RenameDialog::new(theme, input, state.pointer_state);
                rename_dialog.register_mouse_areas(&mut render_result, layout.image);
                frame.set_cursor_position(rename_dialog.cursor_position(layout.image));
                let advance = effects.render_overlay(
                    rename_dialog,
                    overlay.phase,
                    delta,
                    frame,
                    layout.image,
                );
                if advance {
                    render_result.advance_overlay_phase = true;
                    render_result.redraw_required = true;
                }
            }
        }
    }

    render_result
}
