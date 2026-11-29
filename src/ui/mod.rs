mod button;
mod help_dialog;
mod image_pane;
mod overlay;
mod status_bar;

use crate::app::AppState;
use crate::events::Event;
use crate::geometry::{Position, Rect, Size};
use crate::overlay::Overlay as OverlayType;
use crate::ui::help_dialog::HelpDialog;
use crate::ui::image_pane::ImagePane;
use crate::ui::status_bar::StatusBar;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect as RatatuiRect, Size as RatatuiSize};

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
    on_click: Event,
}

impl MouseArea {
    pub fn new(id: WidgetId, area: Rect, on_click: Event) -> Self {
        Self { id, area, on_click }
    }

    pub fn id(&self) -> &WidgetId {
        &self.id
    }

    pub fn on_click(&self) -> &Event {
        &self.on_click
    }

    pub fn contains(&self, position: &Position) -> bool {
        self.area.contains(position)
    }
}

#[derive(Debug, Clone, Default)]
pub struct UiState {
    image_area_cells: Size,
    mouse_areas: Vec<MouseArea>,
}

impl UiState {
    pub fn from_terminal_size(size: Size) -> Result<Self, UiError> {
        let layout = calculate_root_layout(RatatuiSize::try_from(size)?.into());

        Ok(Self {
            image_area_cells: layout.image.as_size().into(),
            mouse_areas: Vec::new(),
        })
    }

    pub fn image_area_cells(&self) -> Size {
        self.image_area_cells
    }

    pub fn mouse_areas(&self) -> &Vec<MouseArea> {
        &self.mouse_areas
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
    status_bar: RatatuiRect,
}

fn calculate_root_layout(area: RatatuiRect) -> AppLayout {
    let layout = Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).split(area);
    AppLayout {
        image: layout[0],
        status_bar: layout[1],
    }
}

pub fn render(app: &AppState, frame: &mut Frame<'_>) -> UiState {
    let layout = calculate_root_layout(frame.area());

    let mut ui_state = UiState {
        image_area_cells: layout.image.as_size().into(),
        mouse_areas: Vec::new(),
    };

    let status_bar = StatusBar::new()
        .file(app.gallery().current())
        .image(app.image())
        .view_state(app.view_state())
        .position(app.gallery().index(), app.gallery().len());
    frame.render_widget(status_bar, layout.status_bar);

    match app.overlay() {
        OverlayType::None => frame.render_widget(ImagePane::new(app.image()), layout.image),
        OverlayType::Help => {
            let help_dialog = HelpDialog::new(*app.pointer_state());
            help_dialog.register_mouse_areas(&mut ui_state, layout.image);
            frame.render_widget(help_dialog, layout.image);
        }
    }

    ui_state
}
