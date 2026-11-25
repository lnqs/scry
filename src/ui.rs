use crate::app::{AppState, ImageView};
use crate::geometry::Size;
use crate::view::ZoomMode;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect, Size as RatatuiSize};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Paragraph};
use ratatui_image::Image;
use std::borrow::Cow;

#[derive(Debug, thiserror::Error)]
pub enum UiError {
    #[error(transparent)]
    IntegerConversion(#[from] std::num::TryFromIntError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UiState {
    image_area_cells: Size,
}

impl UiState {
    pub fn from_terminal_size(size: Size) -> Result<Self, UiError> {
        let layout = calculate_root_layout(RatatuiSize::try_from(size)?.into());

        Ok(Self {
            image_area_cells: layout.image.as_size().into(),
        })
    }

    pub fn image_area_cells(&self) -> Size {
        self.image_area_cells
    }
}

struct AppLayout {
    image: Rect,
    status_bar: Rect,
}

struct StatusBarLayout {
    filename: Rect,
    metadata: Rect,
    view_info: Rect,
    position: Rect,
}

struct MetadataLayout {
    dimensions: Rect,
    file_size: Rect,
}

fn calculate_root_layout(area: Rect) -> AppLayout {
    let layout = Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).split(area);
    AppLayout {
        image: layout[0],
        status_bar: layout[1],
    }
}

fn calculate_status_bar_layout(area: Rect) -> StatusBarLayout {
    let layout = Layout::horizontal([
        Constraint::Min(1),
        Constraint::Length(28),
        Constraint::Length(28),
        Constraint::Length(8),
    ])
    .split(area);

    StatusBarLayout {
        filename: layout[0],
        metadata: layout[1],
        view_info: layout[2],
        position: layout[3],
    }
}

fn calculate_metadata_layout(area: Rect) -> MetadataLayout {
    let layout = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]).split(area);

    MetadataLayout {
        dimensions: layout[0],
        file_size: layout[1],
    }
}

pub fn render(app: &AppState, frame: &mut Frame<'_>) -> UiState {
    let layout = calculate_root_layout(frame.area());

    render_image(app, frame, layout.image);
    render_status_bar(app, frame, layout.status_bar);

    UiState {
        image_area_cells: layout.image.as_size().into(),
    }
}

fn render_image(app: &AppState, frame: &mut Frame<'_>, area: Rect) {
    match app.image() {
        ImageView::Empty => render_centered_message(frame, "No Image", area),
        ImageView::Loading(_) => render_centered_message(frame, "Loading...", area),
        ImageView::Ready(image) => {
            let borrowed_image = image.borrow();
            let protocol = borrowed_image.protocol();
            let size = protocol.size();
            let image_widget = Image::new(protocol);
            frame.render_widget(
                image_widget,
                area.centered(
                    Constraint::Length(size.width),
                    Constraint::Length(size.height),
                ),
            );
        }
        ImageView::Failed(error) => render_centered_message(frame, error.user_message(), area),
    };
}

fn render_centered_message(frame: &mut Frame<'_>, message: impl AsRef<str>, area: Rect) {
    frame.render_widget(
        Paragraph::new(message.as_ref()).alignment(Alignment::Center),
        area.centered(Constraint::Percentage(100), Constraint::Length(1)),
    );
}

fn render_status_bar(app: &AppState, frame: &mut Frame<'_>, area: Rect) {
    render_status_bar_bar(frame, area);
    let layout = calculate_status_bar_layout(area);
    render_filename(app, frame, layout.filename);
    render_metadata(app, frame, layout.metadata);
    render_view_info(app, frame, layout.view_info);
    render_position(app, frame, layout.position);
}

fn render_status_bar_bar(frame: &mut Frame<'_>, area: Rect) {
    frame.render_widget(
        Block::default().style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .fg(Color::Black)
                .bg(Color::Gray),
        ),
        area,
    );
}

fn render_filename(app: &AppState, frame: &mut Frame<'_>, area: Rect) {
    let source = match app.gallery().current() {
        Some(p) => p.to_string_lossy(),
        None => Cow::Borrowed("[unknown]"),
    };
    frame.render_widget(source.as_ref(), area);
}

fn render_metadata(app: &AppState, frame: &mut Frame<'_>, area: Rect) {
    let layout = calculate_metadata_layout(area);

    if let ImageView::Ready(image) = app.image() {
        let borrowed_image = image.borrow();
        let dimensions = borrowed_image.dimensions();
        let image_size = format!("{dimensions} px");
        frame.render_widget(image_size, layout.dimensions);

        let file_size = humansize::format_size(borrowed_image.file_size(), humansize::BINARY);
        frame.render_widget(file_size, layout.file_size);
    };
}

fn render_view_info(app: &AppState, frame: &mut Frame<'_>, area: Rect) {
    let zoom = match app.view_state().zoom() {
        ZoomMode::Fit => Cow::Borrowed("fit"),
        ZoomMode::Original => Cow::Borrowed("original"),
        ZoomMode::Manual(zoom) => {
            let mut zoom = format!("{}%", zoom);
            if app.view_state().preserve_manual_zoom() {
                zoom = format!("{} [keep]", zoom);
            }
            Cow::Owned(zoom)
        }
    };

    frame.render_widget(zoom.as_ref(), area);
}

fn render_position(app: &AppState, frame: &mut Frame<'_>, area: Rect) {
    let text = if app.gallery().is_empty() {
        Cow::Borrowed("[none]")
    } else {
        Cow::Owned(format!(
            "{}/{}",
            app.gallery().index() + 1,
            app.gallery().len()
        ))
    };
    frame.render_widget(
        Paragraph::new(text.as_ref()).alignment(Alignment::Right),
        area,
    );
}
