use crate::ui::button::{Button, ButtonStyle};
use crate::ui::overlay::Overlay;
use crate::ui::theme::Theme;
use crate::ui::{PointerState, RenderResult, WidgetId};
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Constraint, Rect, Size};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget, Wrap};
use std::borrow::Cow;
use std::path::Path;

#[derive(Debug)]
pub struct ConfirmDeleteDialog<'a> {
    theme: Theme,
    pointer_state: PointerState,
    path: &'a Path,
}

impl<'a> ConfirmDeleteDialog<'a> {
    pub fn new(theme: Theme, path: &'a Path, pointer_state: PointerState) -> Self {
        Self {
            theme,
            pointer_state,
            path,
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

    fn cancel_button(&self) -> Button<'static> {
        Button::new(
            self.theme,
            WidgetId::DeleteCancel,
            "Cancel",
            ButtonStyle::Default,
            self.pointer_state,
        )
    }

    fn confirm_button(&self) -> Button<'static> {
        Button::new(
            self.theme,
            WidgetId::DeleteConfirm,
            "Confirm",
            ButtonStyle::Primary,
            self.pointer_state,
        )
    }

    fn overlay_area(area: Rect) -> Rect {
        Overlay::centered_area(area, Size::new(40, 10))
    }
}

impl Widget for ConfirmDeleteDialog<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let overlay_area = Self::overlay_area(area);
        let overlay = Overlay::new(self.theme).title("Delete");
        let inner = overlay.inner(overlay_area);

        let text = vec![Line::from(vec![
            Span::raw("Delete "),
            Span::styled(
                self.path
                    .file_name()
                    .map(|f| f.to_string_lossy())
                    .unwrap_or(Cow::Borrowed("[unknown]")),
                Style::default().bold(),
            ),
            "?".into(),
        ])];
        let paragraph = Paragraph::new(text)
            .wrap(Wrap { trim: true })
            .alignment(Alignment::Center);
        let lines = u16::try_from(paragraph.line_count(inner.width)).unwrap_or(u16::MAX);
        let centered = inner.centered(Constraint::Percentage(100), Constraint::Length(lines | 1));

        let action_areas = Overlay::action_areas(overlay_area, 2);
        let cancel_button = self.cancel_button();
        let confirm_button = self.confirm_button();

        overlay.render(overlay_area, buf);
        paragraph.render(centered, buf);
        cancel_button.render(action_areas[0], buf);
        confirm_button.render(action_areas[1], buf);
    }
}
