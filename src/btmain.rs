use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    widgets::Paragraph,
};
use ratatui_textarea::TextArea;

pub fn render_header(frame: &mut Frame, area: Rect) {
    frame.render_widget(
        Paragraph::new(format!("biggietext v{}", env!("CARGO_PKG_VERSION"))),
        area,
    );
}

pub fn render_text(par: &Paragraph, frame: &mut Frame, area: Rect) {
    frame.render_widget(par, area);
}

pub fn render_textarea(textarea: &TextArea, frame: &mut Frame, area: Rect) {
    let layout = Layout::horizontal([
        Constraint::Length(6),
        Constraint::Fill(1),
        Constraint::Length(13),
    ])
    .split(area);
    frame.render_widget(Paragraph::new("Text:"), layout[0]);
    frame.render_widget(Paragraph::new("Alt+Q to quit"), layout[2]);
    frame.render_widget(textarea, layout[1]);
}
