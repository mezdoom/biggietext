use std::io::Result;

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    layout::{Constraint, Layout},
    style::Stylize,
    widgets::Paragraph,
};
use ratatui_textarea::TextArea;
use tui_big_text::PixelSize;

use crate::btmain::{render_header, render_text, render_textarea};

pub struct Biggietext {
    textarea: TextArea<'static>,
    big_text_itself: String,
    pixel_size: u8,
    quit: bool,
}

impl Default for Biggietext {
    fn default() -> Self {
        Self {
            textarea: TextArea::default(),
            big_text_itself: String::from("Type some text..."),
            pixel_size: 2,
            quit: false,
        }
    }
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
        render_text(
            self.big_text_itself.clone(),
            self.pixel_size(),
            frame,
            main_layout[1],
        );
        render_textarea(&self.textarea, frame, main_layout[2]);
    }

    fn handle_keys(&mut self, key: &KeyEvent) {
        match (key.code, key.modifiers) {
            (KeyCode::Char('q'), KeyModifiers::ALT) => {
                self.quit = true;
                return;
            }
            (KeyCode::Char('p'), KeyModifiers::CONTROL) => {
                if self.pixel_size >= 2 {
                    self.pixel_size = 2;
                    return;
                }
                self.pixel_size += 1;
                return;
            }
            (KeyCode::Char('o'), KeyModifiers::CONTROL) => {
                if self.pixel_size == 0 {
                    return;
                }
                self.pixel_size -= 1;
                return;
            }
            (KeyCode::Enter, _) | (KeyCode::Char('m'), KeyModifiers::CONTROL) => return,
            _ => {
                if self.textarea.input(*key) {
                    self.big_text_itself = self.textarea.lines()[0].clone();
                }
            }
        }
    }

    fn pixel_size(&self) -> (PixelSize, u16, u16) {
        match self.pixel_size {
            0 => (PixelSize::Octant, 4, 4),
            1 => (PixelSize::HalfHeight, 8, 4),
            2 => (PixelSize::Full, 8, 8),
            _ => (PixelSize::Octant, 4, 4),
        }
    }
}
