use crate::geometry::Position;
pub use crate::ui::widget_id::WidgetId;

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
