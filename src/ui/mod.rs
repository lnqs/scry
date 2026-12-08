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
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect as RatatuiRect, Size as RatatuiSize};
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum UiError {
    #[error(transparent)]
    IntegerConversion(#[from] std::num::TryFromIntError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WidgetId(pub &'static str);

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
pub struct UiState {
    image_area_cells: Size,
    mouse_areas: Vec<MouseArea>,
    redraw_required: bool,
}

impl UiState {
    pub fn from_terminal_size(size: Size) -> Result<Self, UiError> {
        let layout = calculate_root_layout(RatatuiSize::try_from(size)?.into(), false);

        Ok(Self {
            image_area_cells: layout.image.as_size().into(),
            mouse_areas: Vec::new(),
            redraw_required: false,
        })
    }

    pub fn image_area_cells(&self) -> Size {
        self.image_area_cells
    }

    pub fn mouse_areas(&self) -> &Vec<MouseArea> {
        &self.mouse_areas
    }

    pub fn redraw_required(&self) -> bool {
        self.redraw_required
    }

    fn push_mouse_area(&mut self, mouse_area: MouseArea) {
        self.mouse_areas.push(mouse_area);
    }
}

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

pub fn render(app: &mut AppState, frame: &mut Frame<'_>, delta: Duration) -> UiState {
    let theme = Theme::new();
    let layout = calculate_root_layout(frame.area(), app.toast().is_some());

    let mut ui_state = UiState {
        image_area_cells: layout.image.as_size().into(),
        mouse_areas: Vec::new(),
        redraw_required: false,
    };

    let checker_block = CheckerBlock::new(theme);
    frame.render_widget(checker_block, frame.area());

    let status_bar = StatusBar::new(
        theme,
        app.overlay().is_some(),
        app.gallery().current(),
        app.image(),
        app.view_state(),
        (app.gallery().index(), app.gallery().len()),
    );
    frame.render_widget(status_bar, layout.status_bar);

    if let Some(toast) = app.toast().clone() {
        let toaster = Toaster::new(theme, &toast);
        let advance = app
            .effects_mut()
            .render_toast(toaster, delta, frame, layout.toaster);
        if advance {
            app.advance_toast_phase();
        }
    }

    let image_mode = match app.overlay() {
        None => ImagePaneMode::Full,
        Some(..) => ImagePaneMode::Background,
    };
    let image_pane = ImagePane::new(theme, app.image(), image_mode);
    image_pane.register_mouse_area(&mut ui_state, layout.image);
    frame.render_widget(image_pane, layout.image);

    if let Some(overlay) = app.overlay().clone() {
        match overlay.kind() {
            OverlayKind::Help => {
                let help_dialog = HelpDialog::new(theme, *app.pointer_state());
                help_dialog.register_mouse_areas(&mut ui_state, layout.image);
                let advance = app.effects_mut().render_overlay(
                    help_dialog,
                    overlay.phase(),
                    delta,
                    frame,
                    layout.image,
                );
                if advance {
                    app.advance_overlay_phase();
                    ui_state.redraw_required = true;
                }
            }
            OverlayKind::Delete(path) => {
                let confirm_dialog = ConfirmDeleteDialog::new(theme, path, *app.pointer_state());
                confirm_dialog.register_mouse_areas(&mut ui_state, layout.image);
                let advance = app.effects_mut().render_overlay(
                    confirm_dialog,
                    overlay.phase(),
                    delta,
                    frame,
                    layout.image,
                );
                if advance {
                    app.advance_overlay_phase();
                    ui_state.redraw_required = true;
                }
            }
            OverlayKind::Rename(_, input) => {
                let rename_dialog = RenameDialog::new(theme, input, *app.pointer_state());
                rename_dialog.register_mouse_areas(&mut ui_state, layout.image);
                frame.set_cursor_position(rename_dialog.cursor_position(layout.image));
                let advance = app.effects_mut().render_overlay(
                    rename_dialog,
                    overlay.phase(),
                    delta,
                    frame,
                    layout.image,
                );
                if advance {
                    app.advance_overlay_phase();
                    ui_state.redraw_required = true;
                }
            }
        }
    }

    ui_state
}
