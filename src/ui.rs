use crate::app::{AppState, ImageView};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Paragraph};
use ratatui_image::{Resize, StatefulImage};
use std::borrow::Cow;

struct AppLayout {
    image: Rect,
    status_bar: Rect,
}

struct StatusBarLayout {
    filename: Rect,
    metadata: Rect,
    position: Rect,
}

struct MetadataLayout {
    dimensions: Rect,
    file_size: Rect,
}

fn create_root_layout(area: Rect) -> AppLayout {
    let layout = Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).split(area);
    AppLayout {
        image: layout[0],
        status_bar: layout[1],
    }
}

fn create_status_bar_layout(area: Rect) -> StatusBarLayout {
    let layout = Layout::horizontal([
        Constraint::Min(1),
        Constraint::Length(28),
        Constraint::Length(8),
    ])
    .split(area);

    StatusBarLayout {
        filename: layout[0],
        metadata: layout[1],
        position: layout[2],
    }
}

fn create_metadata_layout(area: Rect) -> MetadataLayout {
    let layout = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]).split(area);

    MetadataLayout {
        dimensions: layout[0],
        file_size: layout[1],
    }
}

pub fn render(app: &mut AppState, frame: &mut Frame<'_>) {
    let layout = create_root_layout(frame.area());
    render_image(app, frame, layout.image);
    render_status_bar(app, frame, layout.status_bar);
}

fn render_image(app: &mut AppState, frame: &mut Frame<'_>, area: Rect) {
    match app.image_mut() {
        ImageView::Empty => render_centered_message(frame, "No Image", area),
        ImageView::Loading(_) => render_centered_message(frame, "Loading...", area),
        ImageView::Ready(image) => {
            let mut borrowed_image = image.borrow_mut();
            let protocol = borrowed_image.protocol_mut();
            let size = protocol.size_for(Resize::Fit(None), area.as_size());
            let image_widget = StatefulImage::default().resize(Resize::Fit(None));
            frame.render_stateful_widget(
                image_widget,
                area.centered(
                    Constraint::Length(size.width),
                    Constraint::Length(size.height),
                ),
                protocol,
            );
        }
        ImageView::Failed(error) => {
            render_centered_message(frame, format!("Failed to load image: {error}"), area)
        }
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
    let layout = create_status_bar_layout(area);
    render_filename(app, frame, layout.filename);
    render_metadata(app, frame, layout.metadata);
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
    let layout = create_metadata_layout(area);

    if let ImageView::Ready(image) = app.image() {
        let borrowed_image = image.borrow();
        let dimensions = borrowed_image.dimensions();
        let image_size = format!("{}x{} px", dimensions.0, dimensions.1);
        frame.render_widget(image_size, layout.dimensions);

        let file_size = humansize::format_size(borrowed_image.file_size(), humansize::BINARY);
        frame.render_widget(file_size, layout.file_size);
    };
}

fn render_position(app: &AppState, frame: &mut Frame<'_>, area: Rect) {
    let text = if app.gallery().is_empty() {
        Cow::Borrowed("[no images]")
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
