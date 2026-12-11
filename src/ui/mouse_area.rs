use crate::geometry::{Position, Rect};
pub use crate::ui::widget_id::WidgetId;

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
