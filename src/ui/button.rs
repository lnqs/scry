use crate::ui::{MouseArea, PointerState, UiState, WidgetId};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, BorderType, Borders, Clear, Widget};

#[derive(Debug, Copy, Clone)]
pub enum ButtonStyle {
    Default,
    Primary,
}

#[derive(Debug)]
enum ButtonState {
    Idle,
    Hovered,
    Active,
}

#[derive(Debug)]
pub struct Button<'a> {
    id: WidgetId,
    label: Line<'a>,
    style: ButtonStyle,
    pointer_state: PointerState,
}

impl<'a> Button<'a> {
    pub fn new<T: Into<Line<'a>>>(
        id: WidgetId,
        label: T,
        style: ButtonStyle,
        pointer_state: PointerState,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            style,
            pointer_state,
        }
    }

    pub fn register_mouse_area(&self, ui_state: &mut UiState, area: Rect) {
        let mouse_area = MouseArea::new(self.id, area.into());
        ui_state.push_mouse_area(mouse_area);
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
        let (fg, bg, modifier) = match self.style {
            ButtonStyle::Default => match self.state() {
                ButtonState::Idle => (Color::Black, Color::Gray, Modifier::BOLD),
                ButtonState::Hovered => (Color::Black, Color::White, Modifier::BOLD),
                ButtonState::Active => (Color::White, Color::DarkGray, Modifier::BOLD),
            },
            ButtonStyle::Primary => match self.state() {
                ButtonState::Idle => (Color::Black, Color::Cyan, Modifier::BOLD),
                ButtonState::Hovered => (Color::Black, Color::LightCyan, Modifier::BOLD),
                ButtonState::Active => (Color::White, Color::Blue, Modifier::BOLD),
            },
        };

        let block = Block::default()
            .style(Style::default().fg(fg).bg(bg).add_modifier(modifier))
            .border_type(BorderType::QuadrantInside)
            .borders(Borders::ALL)
            .border_style(Style::default().fg(bg).bg(Color::Reset));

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
