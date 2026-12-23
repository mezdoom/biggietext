use ratatui::{Frame, layout::Rect, widgets::Paragraph};

pub fn render_header(frame: &mut Frame, area: Rect) {
    frame.render_widget(
        Paragraph::new(format!("biggietext v{}", env!("CARGO_PKG_VERSION"))),
        area,
    );
}
