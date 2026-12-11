use super::widget_id::WidgetId;
use crate::geometry::{Position, Rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
