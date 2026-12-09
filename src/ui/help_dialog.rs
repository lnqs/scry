use crate::keybindings::help_entries;
use crate::ui::button::{Button, ButtonStyle};
use crate::ui::overlay::Overlay;
use crate::ui::theme::Theme;
use crate::ui::{PointerState, RenderResult, WidgetId};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect, Size};
use ratatui::widgets::Widget;
use ratatui::widgets::{Cell, Row, Table};

#[derive(Debug)]
pub struct HelpDialog {
    theme: Theme,
    pointer_state: PointerState,
}

impl HelpDialog {
    pub fn new(theme: Theme, pointer_state: PointerState) -> Self {
        Self {
            theme,
            pointer_state,
        }
    }

    pub fn register_mouse_areas(&self, ui_state: &mut RenderResult, area: Rect) {
        let overlay_area = Self::overlay_area(area);
        let action_areas = Overlay::action_areas(overlay_area, 1);
        let close_button = self.close_button();
        close_button.register_mouse_area(ui_state, action_areas[0]);
    }

    fn close_button(&self) -> Button<'static> {
        Button::new(
            self.theme,
            WidgetId::HelpClose,
            "Close",
            ButtonStyle::Primary,
            self.pointer_state,
        )
    }

    fn overlay_area(area: Rect) -> Rect {
        Overlay::centered_area(area, Size::new(80, 25))
    }
}

impl Widget for HelpDialog {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let overlay_area = Self::overlay_area(area);
        let overlay = Overlay::new(self.theme).title("Help");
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
