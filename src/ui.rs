use crate::app::AppState;
use ratatui::Frame;
use ratatui::layout::Constraint;
use ratatui_image::{Resize, StatefulImage};

pub fn render(app: &mut AppState, frame: &mut Frame<'_>) {
    let area = frame.area();
    let size = app
        .image
        .protocol
        .size_for(Resize::Fit(None), area.as_size());
    let image_widget = StatefulImage::default().resize(Resize::Fit(None));
    frame.render_stateful_widget(
        image_widget,
        area.centered(
            Constraint::Length(size.width),
            Constraint::Length(size.height),
        ),
        &mut app.image.protocol,
    );
}
