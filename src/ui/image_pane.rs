use crate::image_state::ImageState;
use crate::ui::theme::Theme;
use crate::ui::{MouseArea, RenderResult, WidgetId};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect};
use ratatui::text::Line;
use ratatui::widgets::Widget;
use ratatui_image::Image;
use std::sync::OnceLock;
use std::time::Instant;

#[derive(Debug, Copy, Clone)]
pub enum ImagePaneMode {
    Full,
    Background,
}

#[derive(Debug)]
pub struct ImagePane<'a> {
    theme: Theme,
    image: &'a ImageState,
    mode: ImagePaneMode,
}

impl<'a> ImagePane<'a> {
    pub fn new(theme: Theme, image: &'a ImageState, mode: ImagePaneMode) -> Self {
        Self { theme, image, mode }
    }

    pub fn register_mouse_area(&self, render_result: &mut RenderResult, area: Rect) {
        let mouse_area = MouseArea::new(WidgetId::Image, area.into());
        render_result.push_mouse_area(mouse_area);
    }

    fn render_centered_message<T: Into<Line<'a>>>(&self, message: T, area: Rect, buf: &mut Buffer) {
        let line = message.into().style(self.theme.image_message_style);
        let centered = area.centered(
            Constraint::Length(u16::try_from(line.width()).unwrap_or(u16::MAX)),
            Constraint::Length(1),
        );
        line.render(centered, buf);
    }

    fn loading_spinner() -> char {
        static CLOCK: OnceLock<Instant> = OnceLock::new();
        const FRAMES: &[char] = &['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

        let ms = CLOCK.get_or_init(Instant::now).elapsed().as_millis();
        FRAMES[(ms / 75) as usize % FRAMES.len()]
    }
}

impl Widget for ImagePane<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        match self.image {
            ImageState::Empty => self.render_centered_message("No Image", area, buf),
            ImageState::Loading(_) => self.render_centered_message(
                format!("{} Loading...", Self::loading_spinner()),
                area,
                buf,
            ),
            ImageState::Ready(image) | ImageState::Updating(image, _) => {
                let borrowed_image = image.borrow();
                let protocol = match self.mode {
                    ImagePaneMode::Full => borrowed_image.protocol(),
                    ImagePaneMode::Background => borrowed_image.halfblock_protocol(),
                };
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
            ImageState::Failed(error) => {
                self.render_centered_message(error.user_message(), area, buf)
            }
        };
    }
}
