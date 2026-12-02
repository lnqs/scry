use crate::ui::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect, Size};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Clear, Padding, Widget};
use std::rc::Rc;

static PADDING: Padding = Padding::new(2, 2, 1, 0);

#[derive(Debug)]
pub struct Overlay<'a> {
    theme: Theme,
    title: Line<'a>,
}

impl<'a> Overlay<'a> {
    pub fn new(theme: Theme) -> Self {
        Self {
            theme,
            title: Line::default(),
        }
    }

    pub fn title<T: Into<Line<'a>>>(self, title: T) -> Self {
        Self {
            title: title.into(),
            ..self
        }
    }

    pub fn inner(&self, area: Rect) -> Rect {
        Self::calculate_layout(area)[0]
    }

    pub fn centered_area(available: Rect, preferred: Size) -> Rect {
        available.centered(
            Constraint::Length(preferred.width.min(available.width.saturating_sub(2))),
            Constraint::Length(preferred.height.min(available.height.saturating_sub(2))),
        )
    }

    pub fn action_areas(area: Rect, num_actions: usize) -> Vec<Rect> {
        let actions_area = Self::calculate_layout(area)[1];

        Layout::horizontal(
            std::iter::once(Constraint::Fill(1))
                .chain((0..num_actions).map(|_| Constraint::Length(12)))
                .collect::<Vec<_>>(),
        )
        .split(actions_area)
        .iter()
        .skip(1)
        .copied()
        .collect::<Vec<_>>()
    }

    fn calculate_layout(area: Rect) -> Rc<[Rect]> {
        let inner = Rect {
            x: area.x + PADDING.left + 1,
            y: area.y + PADDING.top + 1,
            width: area.width.saturating_sub(PADDING.left + PADDING.right + 2),
            height: area.height.saturating_sub(PADDING.top + PADDING.bottom + 2),
        };
        Layout::vertical([Constraint::Fill(1), Constraint::Length(3)]).split(inner)
    }
}

impl Widget for Overlay<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default()
            .title(self.title)
            .style(self.theme.overlay_style)
            .border_type(self.theme.overlay_border)
            .borders(Borders::ALL);

        Clear.render(area, buf);
        block.render(area, buf);
    }
}
