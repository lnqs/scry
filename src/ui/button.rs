use super::theme::Theme;
use super::{MouseArea, PointerState, RenderResult, WidgetId};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Clear, Widget};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Default,
    Primary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ButtonState {
    Idle,
    Hovered,
    Active,
}

#[derive(Debug)]
pub struct Button<'a> {
    theme: Theme,
    id: WidgetId,
    label: Line<'a>,
    style: ButtonStyle,
    pointer_state: PointerState,
}

impl<'a> Button<'a> {
    pub fn new<T: Into<Line<'a>>>(
        theme: Theme,
        id: WidgetId,
        label: T,
        style: ButtonStyle,
        pointer_state: PointerState,
    ) -> Self {
        Self {
            theme,
            id,
            label: label.into(),
            style,
            pointer_state,
        }
    }

    pub fn register_mouse_area(&self, render_result: &mut RenderResult, area: Rect) {
        let mouse_area = MouseArea::new(self.id, area.into());
        render_result.push_mouse_area(mouse_area);
    }

    fn state(&self) -> ButtonState {
        if let Some(hovered_area) = self.pointer_state.hovered_area()
            && *hovered_area == self.id
        {
            if self.pointer_state.left_pressed() {
                return ButtonState::Active;
            } else {
                return ButtonState::Hovered;
            }
        }

        ButtonState::Idle
    }
}

impl Widget for Button<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let theme = match self.style {
            ButtonStyle::Default => self.theme.default_button,
            ButtonStyle::Primary => self.theme.primary_button,
        };

        let style = match self.state() {
            ButtonState::Idle => theme.idle,
            ButtonState::Hovered => theme.hovered,
            ButtonState::Active => theme.active,
        };

        let block = Block::default()
            .style(style)
            .border_type(self.theme.button_border)
            .borders(Borders::ALL)
            .border_style(
                Style::default()
                    .fg(style.bg.unwrap_or(Color::Reset))
                    .bg(self.theme.overlay_style.bg.unwrap_or(Color::Reset)),
            );

        let inner = block.inner(area);
        let mut centered = inner.centered(
            Constraint::Length(u16::try_from(self.label.width()).unwrap_or(u16::MAX)),
            Constraint::Length(1),
        );
        centered.x = centered
            .x
            .saturating_sub(inner.width.wrapping_sub(centered.width) & 1);

        Clear.render(area, buf);
        block.render(area, buf);
        self.label.render(centered, buf);
    }
}
