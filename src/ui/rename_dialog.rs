use crate::ui::button::{Button, ButtonStyle};
use crate::ui::overlay::Overlay;
use crate::ui::text_input::TextInput;
use crate::ui::theme::Theme;
use crate::ui::{PointerState, RenderResult, WidgetId};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Position, Rect, Size};
use ratatui::widgets::Widget;
use tui_input::Input;

#[derive(Debug)]
pub struct RenameDialog<'a> {
    theme: Theme,
    pointer_state: PointerState,
    input: &'a Input,
}

impl<'a> RenameDialog<'a> {
    pub fn new(theme: Theme, input: &'a Input, pointer_state: PointerState) -> Self {
        Self {
            theme,
            pointer_state,
            input,
        }
    }

    pub fn register_mouse_areas(&self, render_result: &mut RenderResult, area: Rect) {
        let overlay_area = Self::overlay_area(area);
        let action_areas = Overlay::action_areas(overlay_area, 2);
        let cancel_button = self.cancel_button();
        let confirm_button = self.confirm_button();
        cancel_button.register_mouse_area(render_result, action_areas[0]);
        confirm_button.register_mouse_area(render_result, action_areas[1]);
    }

    pub fn cursor_position(&self, area: Rect) -> Position {
        let overlay_area = Self::overlay_area(area);
        let overlay = Overlay::new(self.theme);
        let inner = overlay.inner(overlay_area);
        let centered = inner.centered(Constraint::Percentage(100), Constraint::Length(3));
        TextInput::cursor_position(self.input, centered)
    }

    fn cancel_button(&self) -> Button<'static> {
        Button::new(
            self.theme,
            WidgetId::RenameCancel,
            "Cancel",
            ButtonStyle::Default,
            self.pointer_state,
        )
    }

    fn confirm_button(&self) -> Button<'static> {
        Button::new(
            self.theme,
            WidgetId::RenameConfirm,
            "Confirm",
            ButtonStyle::Primary,
            self.pointer_state,
        )
    }

    fn overlay_area(area: Rect) -> Rect {
        Overlay::centered_area(area, Size::new(40, 10))
    }
}

impl Widget for RenameDialog<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let overlay_area = Self::overlay_area(area);
        let overlay = Overlay::new(self.theme).title("Rename");
        let inner = overlay.inner(overlay_area);

        let text_input = TextInput::new(self.theme, self.input);
        let centered = inner.centered(Constraint::Percentage(100), Constraint::Length(3));

        let action_areas = Overlay::action_areas(overlay_area, 2);
        let cancel_button = self.cancel_button();
        let confirm_button = self.confirm_button();

        overlay.render(overlay_area, buf);
        text_input.render(centered, buf);
        cancel_button.render(action_areas[0], buf);
        confirm_button.render(action_areas[1], buf);
    }
}
