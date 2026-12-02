use crate::ui::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::Widget;

#[derive(Debug)]
pub struct CheckerBlock {
    theme: Theme,
}

impl CheckerBlock {
    pub fn new(theme: Theme) -> Self {
        Self { theme }
    }
}

impl Widget for CheckerBlock {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let style_a = Style::default()
            .bg(self.theme.checker_a)
            .fg(self.theme.checker_a);
        let style_b = Style::default()
            .bg(self.theme.checker_b)
            .fg(self.theme.checker_b);

        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                let style = if ((x - area.x) / 2 + (y - area.y)).is_multiple_of(2) {
                    style_a
                } else {
                    style_b
                };

                if let Some(cell) = buf.cell_mut((x, y)) {
                    cell.set_char(' ');
                    cell.set_style(style);
                }
            }
        }
    }
}
