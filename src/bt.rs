use std::io::Result;

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    layout::{Constraint, Layout},
    style::Stylize,
    widgets::Paragraph,
};
use ratatui_textarea::TextArea;

use crate::btmain::{render_header, render_text, render_textarea};

#[derive(Default)]
pub struct Biggietext {
    textarea: TextArea<'static>,
    big_text_itself: Paragraph<'static>,
    quit: bool,
}

impl Biggietext {
    pub fn run(&mut self, term: &mut DefaultTerminal) -> Result<()> {
        while !self.quit {
            term.draw(|frame| self.render(frame))?;
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    self.handle_keys(&key);
                }
                Event::Resize(..) => {}
                _ => {}
            }
        }
        Ok(())
    }

    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        if area.width < 50 || area.height < 25 {
            frame.render_widget(
                Paragraph::new(format!(
                    "Terminal too small\nRequired: 50x25\nCurrent {}x{}",
                    area.width, area.height
                ))
                .bold()
                .centered(),
                area,
            );
            return;
        }
        let main_layout = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .split(area);
        render_header(frame, main_layout[0]);
        render_text(&self.big_text_itself, frame, main_layout[1]);
        render_textarea(&self.textarea, frame, main_layout[2]);
    }

    fn handle_keys(&mut self, key: &KeyEvent) {
        match (key.code, key.modifiers) {
            (KeyCode::Char('q'), KeyModifiers::ALT) => {
                self.quit = true;
            }
            _ => {}
        }
    }
}
