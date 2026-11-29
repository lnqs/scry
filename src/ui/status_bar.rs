use crate::app::ImageView;
use crate::view::{ViewState, ZoomMode};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Widget};
use std::borrow::Cow;
use std::path::Path;

#[derive(Debug)]
pub struct StatusBar<'a> {
    file: Option<Cow<'a, str>>,
    image: Option<&'a ImageView>,
    view_state: Option<&'a ViewState>,
    position: Option<(usize, usize)>,
}

impl<'a> StatusBar<'a> {
    pub fn new() -> Self {
        Self {
            file: None,
            image: None,
            view_state: None,
            position: None,
        }
    }

    pub fn file(mut self, path: Option<&'a Path>) -> Self {
        if let Some(path) = path {
            self.file = path.file_name().map(|f| f.to_string_lossy());
        };

        self
    }

    pub fn image(mut self, image: &'a ImageView) -> Self {
        self.image = Some(image);
        self
    }

    pub fn view_state(mut self, view_state: &'a ViewState) -> Self {
        self.view_state = Some(view_state);
        self
    }

    pub fn position(mut self, index: usize, total: usize) -> Self {
        self.position = Some((index, total));
        self
    }

    fn render_filename(&self, area: Rect, buf: &mut Buffer) {
        let file = match self.file {
            Some(ref file) => file,
            None => "[unknown]",
        };

        let line = Line::raw(file);
        line.render(area, buf);
    }

    fn render_metadata(&self, area: Rect, buf: &mut Buffer) {
        if let Some(image) = self.image
            && let ImageView::Ready(image) = image
        {
            let layout = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]).split(area);
            let borrowed_image = image.borrow();
            let dimensions = borrowed_image.dimensions();
            let image_size = Line::raw(format!("{dimensions} px"));
            image_size.render(layout[0], buf);

            let file_size = Line::raw(humansize::format_size(
                borrowed_image.file_size(),
                humansize::BINARY,
            ));
            file_size.render(layout[1], buf);
        };
    }

    fn render_view_info(&self, area: Rect, buf: &mut Buffer) {
        if let Some(view_state) = self.view_state {
            let zoom = match view_state.zoom() {
                ZoomMode::Fit => Cow::Borrowed("fit"),
                ZoomMode::Original => Cow::Borrowed("original"),
                ZoomMode::Manual(zoom) => {
                    let mut zoom = format!("{}%", zoom);
                    if view_state.preserve_manual_zoom() {
                        zoom = format!("{} [keep]", zoom);
                    }
                    Cow::Owned(zoom)
                }
            };

            let line = Line::raw(zoom);
            line.render(area, buf);
        };
    }

    fn render_position(&self, area: Rect, buf: &mut Buffer) {
        if let Some((index, total)) = self.position {
            let position = if total > 0 {
                Cow::Owned(format!("{}/{}", index + 1, total))
            } else {
                Cow::Borrowed("[none]")
            };
            let line = Line::raw(position);
            line.render(area, buf);
        };
    }
}

impl Widget for StatusBar<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default().style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .fg(Color::Black)
                .bg(Color::Gray),
        );
        block.render(area, buf);

        let layout = Layout::horizontal([
            Constraint::Min(1),
            Constraint::Length(28),
            Constraint::Length(28),
            Constraint::Length(8),
        ])
        .split(area);

        self.render_filename(layout[0], buf);
        self.render_metadata(layout[1], buf);
        self.render_view_info(layout[2], buf);
        self.render_position(layout[3], buf);
    }
}
