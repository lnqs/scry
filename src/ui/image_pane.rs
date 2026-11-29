use crate::app::ImageView;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect};
use ratatui::text::Line;
use ratatui::widgets::Widget;
use ratatui_image::Image;

#[derive(Debug)]
pub struct ImagePane<'a> {
    image: &'a ImageView,
}

impl<'a> ImagePane<'a> {
    pub fn new(image: &'a ImageView) -> Self {
        Self { image }
    }

    fn render_centered_message<T: Into<Line<'a>>>(message: T, area: Rect, buf: &mut Buffer) {
        let line = message.into();
        let centered = area.centered(
            Constraint::Length(u16::try_from(line.width()).unwrap_or(u16::MAX)),
            Constraint::Length(1),
        );
        line.render(centered, buf);
    }
}

impl Widget for ImagePane<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        match self.image {
            ImageView::Empty => Self::render_centered_message("No Image", area, buf),
            ImageView::Loading(_) => Self::render_centered_message("Loading...", area, buf),
            ImageView::Ready(image) => {
                let borrowed_image = image.borrow();
                let protocol = borrowed_image.protocol();
                let size = protocol.size();
                let image_widget = Image::new(protocol);

                image_widget.render(
                    area.centered(
                        Constraint::Length(size.width),
                        Constraint::Length(size.height),
                    ),
                    buf,
                );
            }
            ImageView::Failed(error) => {
                Self::render_centered_message(error.user_message(), area, buf)
            }
        };
    }
}
