use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::Line,
    widgets::Paragraph,
};
use ratatui_textarea::TextArea;
use tui_big_text::{BigText, PixelSize};

pub fn render_header(frame: &mut Frame, area: Rect) {
    let layout = Layout::horizontal([Constraint::Length(17), Constraint::Fill(1)]).split(area);
    frame.render_widget(
        Paragraph::new(format!("biggietext v{}", env!("CARGO_PKG_VERSION"))).bold(),
        layout[0],
    );
    frame.render_widget(Paragraph::new("maero.surge.sh").right_aligned(), layout[1]);
}

pub fn render_text(par: String, pixel_size: PixelSize, frame: &mut Frame, area: Rect) {
    if par.trim().is_empty() {
        return;
    }
    frame.render_widget(
        BigText::builder()
            .centered()
            .pixel_size(pixel_size)
            .lines(vec![Line::from(par)])
            .build(),
        area,
    );
}

pub fn render_textarea(textarea: &TextArea, frame: &mut Frame, area: Rect) {
    let layout = Layout::horizontal([
        Constraint::Length(6),
        Constraint::Fill(1),
        Constraint::Length(24),
    ])
    .split(area);
    frame.render_widget(Paragraph::new("Text:"), layout[0]);
    frame.render_widget(Paragraph::new("Alt+Q quit, ^P/^O resize"), layout[2]);
    frame.render_widget(textarea, layout[1]);
}
