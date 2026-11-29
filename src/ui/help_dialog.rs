use crate::events::Event;
use crate::keybindings::{OverlayInteraction, help_entries};
use crate::ui::button::Button;
use crate::ui::overlay::Overlay;
use crate::ui::{PointerState, UiState, WidgetId};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect, Size};
use ratatui::widgets::Widget;
use ratatui::widgets::{Cell, Row, Table};

#[derive(Debug)]
pub struct HelpDialog {
    pointer_state: PointerState,
}

impl HelpDialog {
    pub fn new(pointer_state: PointerState) -> Self {
        Self { pointer_state }
    }

    pub fn register_mouse_areas(&self, ui_state: &mut UiState, area: Rect) {
        let overlay_area = Self::overlay_area(area);
        let action_areas = Overlay::action_areas(overlay_area, 1);
        let close_button = self.close_button();
        close_button.register_mouse_area(ui_state, action_areas[0]);
    }

    fn close_button(&self) -> Button<'static> {
        Button::new(
            WidgetId("help.close"),
            "Close",
            self.pointer_state,
            Event::OverlayInteraction(OverlayInteraction::Close),
        )
    }

    fn overlay_area(area: Rect) -> Rect {
        Overlay::centered_area(area, Size::new(80, 20))
    }
}

impl Widget for HelpDialog {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let overlay_area = Self::overlay_area(area);
        let overlay = Overlay::new().title("Help");
        let inner = overlay.inner(overlay_area);

        let rows = help_entries().map(|(keys, help)| Row::new([Cell::new(keys), Cell::new(help)]));
        let widths = [Constraint::Length(28), Constraint::Fill(1)];
        let table = Table::new(rows, widths);

        let action_areas = Overlay::action_areas(overlay_area, 1);
        let close_button = self.close_button();

        overlay.render(overlay_area, buf);
        table.render(inner, buf);
        close_button.render(action_areas[0], buf);
    }
}
