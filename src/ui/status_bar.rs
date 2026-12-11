use crate::image_state::ImageState;
use crate::image_viewport::{ViewState, ZoomMode};
use crate::ui::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Widget};
use std::borrow::Cow;
use std::path::Path;

#[derive(Debug)]
pub struct StatusBar<'a> {
    theme: Theme,
    dim: bool,
    path: Option<&'a Path>,
    image: &'a ImageState,
    view_state: &'a ViewState,
    position: (usize, usize),
}

impl<'a> StatusBar<'a> {
    pub fn new(
        theme: Theme,
        dim: bool,
        path: Option<&'a Path>,
        image: &'a ImageState,
        view_state: &'a ViewState,
        position: (usize, usize),
    ) -> Self {
        Self {
            theme,
            dim,
            path,
            image,
            view_state,
            position,
        }
    }

    fn zoom(&self) -> Cow<'_, str> {
        match self.view_state.zoom() {
            ZoomMode::Fit => Cow::Borrowed("fit"),
            ZoomMode::Original => Cow::Borrowed("original"),
            ZoomMode::Manual(zoom) => {
                let mut zoom = format!("{}%", zoom);
                if self.view_state.preserve_manual_zoom() {
                    zoom = format!("{} [keep]", zoom);
                }
                Cow::Owned(zoom)
            }
        }
    }

    pub fn file(&self) -> Cow<'_, str> {
        self.path
            .and_then(|path| path.file_name())
            .map(|filename| filename.to_string_lossy())
            .unwrap_or_else(|| Cow::Borrowed("unknown"))
    }

    pub fn dimensions(&self) -> Cow<'_, str> {
        if let ImageState::Ready(image) | ImageState::Updating(image, _) = self.image {
            let borrowed_image = image.borrow();
            let dimensions = borrowed_image.dimensions();
            return Cow::Owned(format!("{dimensions} px"));
        };

        Cow::Borrowed("")
    }

    pub fn size(&self) -> Cow<'_, str> {
        if let ImageState::Ready(image) | ImageState::Updating(image, _) = self.image {
            let borrowed_image = image.borrow();
            return Cow::Owned(humansize::format_size(
                borrowed_image.file_size(),
                humansize::BINARY,
            ));
        };

        Cow::Borrowed("")
    }

    fn position(&self) -> Cow<'_, str> {
        let (index, total) = self.position;
        if total > 0 {
            Cow::Owned(format!("{}/{}", index + 1, total))
        } else {
            Cow::Borrowed("[none]")
        }
    }

    fn fill_segment(&self, area: Rect, text: &str, style: Style, buf: &mut Buffer) {
        let style = if self.dim { style.dim() } else { style };

        let block = Block::default().style(style);
        let line = Line::raw(text);

        block.render(area, buf);
        line.render(area, buf);
    }

    fn segment_width(text: &str) -> u16 {
        u16::try_from(text.chars().count()).unwrap_or(u16::MAX)
    }
}

impl Widget for StatusBar<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mode = format!(" {} ", self.zoom().to_uppercase());
        let file = format!(" {} ", self.file());
        let dimensions = format!(" {} ", self.dimensions());
        let size = format!(" {} ", self.size());
        let position = format!(" {} ", self.position());

        let layout = Layout::horizontal([
            Constraint::Length(Self::segment_width(&mode)),
            Constraint::Min(1),
            Constraint::Length(Self::segment_width(&dimensions)),
            Constraint::Length(Self::segment_width(&size)),
            Constraint::Length(Self::segment_width(&position)),
        ])
        .split(area);

        self.fill_segment(layout[0], &mode, self.theme.status_accent_style, buf);
        self.fill_segment(layout[1], &file, self.theme.status_style, buf);
        self.fill_segment(layout[2], &dimensions, self.theme.status_dim_style, buf);
        self.fill_segment(layout[3], &size, self.theme.status_dim_style, buf);
        self.fill_segment(layout[4], &position, self.theme.status_accent_style, buf);
    }
}
