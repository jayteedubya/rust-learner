use std::{fs, io};

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, List, ListState, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};

use rust_learner::lessons::Lesson;

enum View {
    Menu,
    Preview(String),
    Lesson { markdown: String, source: String },
}

struct App<'a> {
    lessons: &'a [Lesson],
    selection: ListState,
    view: View,
    text_width: u16,
}

pub fn run(lessons: &[Lesson]) -> io::Result<()> {
    let mut app = App {
        lessons,
        selection: ListState::default().with_selected((!lessons.is_empty()).then_some(0)),
        view: View::Menu,
        text_width: 33,
    };

    ratatui::run(|terminal| app.run(terminal))
}

impl App<'_> {
    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        loop {
            terminal.draw(|frame| self.draw(frame))?;
            if let Event::Key(key) = event::read()?
                && key.kind != KeyEventKind::Release
                && self.handle_key(key.code)?
            {
                return Ok(());
            }
        }
    }

    fn handle_key(&mut self, key: KeyCode) -> io::Result<bool> {
        match (&self.view, key) {
            (_, KeyCode::Char('q')) => return Ok(true),
            (View::Menu, KeyCode::Esc) => return Ok(true),
            (View::Menu, KeyCode::Up) => {
                if let Some(index) = self.selection.selected() {
                    self.selection.select(Some(index.saturating_sub(1)));
                }
            }
            (View::Menu, KeyCode::Down) => {
                if let Some(index) = self.selection.selected() {
                    self.selection
                        .select(Some((index + 1).min(self.lessons.len() - 1)));
                }
            }
            (View::Menu, KeyCode::Char('p')) => {
                if let Some(index) = self.selection.selected() {
                    self.view = View::Preview(fs::read_to_string(&self.lessons[index].markdown)?);
                }
            }
            (View::Menu | View::Preview(_), KeyCode::Enter) => {
                if let Some(index) = self.selection.selected() {
                    let lesson = &self.lessons[index];
                    self.view = View::Lesson {
                        markdown: fs::read_to_string(&lesson.markdown)?,
                        source: fs::read_to_string(lesson.starter_path())?,
                    };
                }
            }
            (_, KeyCode::Esc) => self.view = View::Menu,
            (View::Lesson { .. }, KeyCode::Left) => self.text_width = (self.text_width - 5).max(20),
            (View::Lesson { .. }, KeyCode::Right) => {
                self.text_width = (self.text_width + 5).min(80)
            }
            _ => {}
        }
        Ok(false)
    }

    fn draw(&mut self, frame: &mut Frame<'_>) {
        use Constraint::{Length, Min, Percentage};

        let [body, footer] = Layout::vertical([Min(0), Length(1)]).areas(frame.area());
        let lesson_name = self
            .selection
            .selected()
            .map(|index| {
                let lesson = &self.lessons[index];
                format!("{}/{}", lesson.unit, lesson.name)
            })
            .unwrap_or_default();

        let legend = match &self.view {
            View::Menu => {
                let block = Block::bordered().title("Rust Learner");
                if self.lessons.is_empty() {
                    let message =
                        "No lessons found. Add units to ./units or pass a units directory.";
                    frame.render_widget(
                        Paragraph::new(message)
                            .block(block)
                            .wrap(Wrap { trim: true }),
                        body,
                    );
                } else {
                    let entries = self
                        .lessons
                        .iter()
                        .map(|lesson| format!("{}/{}", lesson.unit, lesson.name));
                    let list = List::new(entries)
                        .block(block)
                        .highlight_symbol("> ")
                        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
                    frame.render_stateful_widget(list, body, &mut self.selection);
                }
                "Menu | ↑↓ Select · P Preview · Enter Open · Q Quit"
            }
            View::Preview(markdown) => {
                let preview = Paragraph::new(markdown.as_str())
                    .block(Block::bordered().title(format!("Preview {lesson_name}")))
                    .wrap(Wrap { trim: false });
                frame.render_widget(preview, body);
                "Preview | Enter Open · Esc Menu · Q Quit"
            }
            View::Lesson { markdown, source } => {
                let [upper, terminal] = Layout::vertical([Min(0), Percentage(30)]).areas(body);
                let [lesson, code] = Layout::horizontal([
                    Percentage(self.text_width),
                    Percentage(100 - self.text_width),
                ])
                .areas(upper);
                frame.render_widget(
                    Paragraph::new(markdown.as_str())
                        .block(Block::bordered().title(lesson_name))
                        .wrap(Wrap { trim: false }),
                    lesson,
                );
                frame.render_widget(
                    Paragraph::new(source.as_str()).block(Block::bordered().title("Starter code")),
                    code,
                );
                frame.render_widget(Block::bordered().title("Terminal"), terminal);
                "Lesson | ←→ Resize · Esc Menu · Q Quit"
            }
        };

        frame.render_widget(Paragraph::new(legend), footer);
    }
}
