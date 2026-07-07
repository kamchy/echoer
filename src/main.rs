use std::io;

use crossterm::event::{self, KeyCode, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    style::Style,
    text::{Line, Span},
    widgets::{Block, Paragraph, Widget},
};

fn main() -> io::Result<()> {
    let mut term = ratatui::init();
    let result = Echoer::new().run(&mut term);
    ratatui::restore();
    result
}

#[derive(Debug, Default)]
struct Echoer {
    napis: String,
    znaki: String,
    koniec: bool,
}
impl Echoer {
    fn new() -> Self {
        Echoer {
            napis: "Jello".to_owned(),
            znaki: String::new(),
            koniec: false,
        }
    }
    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.koniec {
            terminal.draw(|frame| self.draw(frame))?;
            if let event::Event::Key(key) = event::read()? {
                self.handle_key_event(key)
            }
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area())
    }

    fn handle_key_event(&mut self, key: event::KeyEvent) {
        if key.kind == KeyEventKind::Press {
            match key.code {
                KeyCode::Esc => self.koniec = true,
                KeyCode::Char(_) => self.znaki = format!("{} - {}", key.modifiers, key.code),
                _ => (),
            }
        }
    }
}
impl Widget for &Echoer {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let napis = &self.napis;
        let s_styled = Span::styled(napis, Style::new().blue().on_dark_gray());
        let s_echoed = Span::styled(napis.to_uppercase(), Style::new().yellow().on_magenta());
        let s_znaki = Span::styled(&self.znaki, Style::default().light_magenta());
        let line = Line::from(vec![s_styled, s_echoed, s_znaki]);

        let my_border = Block::bordered().title_top("Echoer widget - ESC to exit");
        Paragraph::new(line).block(my_border).render(area, buf);
    }
}
