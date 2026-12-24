use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    widgets::Paragraph,
};
use ratatui_textarea::TextArea;
use textwrap::wrap;
use tui_big_text::{BigText, PixelSize};

pub fn render_header(frame: &mut Frame, area: Rect) {
    let layout = Layout::horizontal([Constraint::Length(17), Constraint::Fill(1)]).split(area);
    frame.render_widget(
        Paragraph::new(format!("biggietext v{}", env!("CARGO_PKG_VERSION"))).bold(),
        layout[0],
    );
    frame.render_widget(Paragraph::new("maero.surge.sh").right_aligned(), layout[1]);
}

pub fn render_text(par: String, pixel_size: (PixelSize, u16, u16), frame: &mut Frame, area: Rect) {
    if par.trim().is_empty() {
        return;
    }
    let max = (area.width / pixel_size.1) as usize;
    let wrapped_text = wrap(par.as_str(), max);
    frame.render_widget(
        BigText::builder()
            .centered()
            .pixel_size(pixel_size.0)
            .lines(
                wrapped_text
                    .iter()
                    .map(|l| (*l).to_string().into())
                    .collect::<Vec<_>>(),
            )
            .build(),
        area.centered_vertically(Constraint::Length(pixel_size.2 * wrapped_text.len() as u16)),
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
