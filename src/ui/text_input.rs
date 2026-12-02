use crate::ui::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Widget};
use tui_input::Input;

#[derive(Debug)]
pub struct TextInput<'a> {
    theme: Theme,
    input: &'a Input,
}

impl<'a> TextInput<'a> {
    pub fn new(theme: Theme, input: &'a Input) -> Self {
        Self { theme, input }
    }

    pub fn cursor_position(input: &Input, area: Rect) -> Position {
        let scroll = Self::scroll(input, area);
        let x = u16::try_from(input.visual_cursor().max(scroll.into()))
            .unwrap_or(u16::MAX)
            .min(area.width.saturating_sub(3))
            .saturating_add(1);
        Position::new(area.x.saturating_add(x), area.y.saturating_add(1))
    }

    fn scroll(input: &Input, area: Rect) -> u16 {
        let width = area.width.saturating_sub(3);
        let scroll = input.visual_scroll(width.into());
        u16::try_from(scroll).unwrap_or(u16::MAX)
    }
}

impl Widget for TextInput<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default()
            .style(self.theme.input_style)
            .border_type(self.theme.input_border)
            .borders(Borders::ALL)
            .border_style(
                Style::default()
                    .fg(self.theme.input_style.bg.unwrap_or(Color::Reset))
                    .bg(self.theme.overlay_style.bg.unwrap_or(Color::Reset)),
            );

        let inner = block.inner(area);
        let scroll = Self::scroll(self.input, area);
        let paragraph = Paragraph::new(self.input.value()).scroll((0, scroll));

        Clear.render(area, buf);
        block.render(area, buf);
        paragraph.render(inner, buf);
    }
}
