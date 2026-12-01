use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Widget};
use tui_input::Input;

#[derive(Debug)]
pub struct TextInput<'a> {
    input: &'a Input,
}

impl<'a> TextInput<'a> {
    pub fn new(input: &'a Input) -> Self {
        Self { input }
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
            .style(Style::default().fg(Color::Black).bg(Color::Gray).bold())
            .border_type(BorderType::QuadrantInside)
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Gray).bg(Color::Reset));

        let inner = block.inner(area);
        let scroll = Self::scroll(self.input, area);
        let paragraph = Paragraph::new(self.input.value()).scroll((0, scroll));

        Clear.render(area, buf);
        block.render(area, buf);
        paragraph.render(inner, buf);
    }
}
