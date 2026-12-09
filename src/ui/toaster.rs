use crate::overlay::{Toast, ToastKind};
use crate::ui::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Constraint, Rect};
use ratatui::style::Style;
use ratatui::widgets::{Block, Clear, Paragraph, Widget, Wrap};

#[derive(Debug)]
pub struct Toaster<'a> {
    theme: Theme,
    toast: &'a Toast,
}

impl<'a> Toaster<'a> {
    pub fn new(theme: Theme, toast: &'a Toast) -> Self {
        Self { theme, toast }
    }

    pub fn toast(&self) -> &Toast {
        self.toast
    }
}

impl Widget for Toaster<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let (fg, bg, modifier) = match self.toast.kind {
            ToastKind::Info => (
                self.theme.toast_info_fg,
                self.theme.toast_info_bg,
                self.theme.toast_info_modifier,
            ),
            ToastKind::Error => (
                self.theme.toast_error_fg,
                self.theme.toast_error_bg,
                self.theme.toast_error_modifier,
            ),
        };

        let block = Block::default().style(Style::default().fg(fg).bg(bg).add_modifier(modifier));
        let inner = block.inner(area);

        let paragraph = Paragraph::new(self.toast.message.clone())
            .wrap(Wrap { trim: true })
            .alignment(Alignment::Center);
        let lines = u16::try_from(paragraph.line_count(inner.width)).unwrap_or(u16::MAX);
        let centered = inner.centered(Constraint::Percentage(100), Constraint::Length(lines | 1));

        Clear.render(area, buf);
        block.render(area, buf);
        paragraph.render(centered, buf);
    }
}
