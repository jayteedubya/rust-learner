use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::theme;

pub struct Editor {
    path: PathBuf,
    text: String,
    saved: String,
    cursor: usize,
    top: u16,
    left: u16,
}

impl Editor {
    pub fn open(path: PathBuf) -> io::Result<Self> {
        let text = fs::read_to_string(&path)?.replace("\r\n", "\n");
        Ok(Self {
            path,
            saved: text.clone(),
            text,
            cursor: 0,
            top: 0,
            left: 0,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn is_dirty(&self) -> bool {
        self.text != self.saved
    }

    pub fn save(&mut self) -> io::Result<()> {
        if self.is_dirty() {
            fs::write(&self.path, &self.text)?;
            self.saved.clone_from(&self.text);
        }
        Ok(())
    }

    pub fn edit(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char(character) => self.insert(&character.to_string()),
            KeyCode::Enter => self.insert("\n"),
            KeyCode::Tab => self.insert("    "),
            KeyCode::Backspace => {
                let previous = self.previous_character();
                self.text.drain(previous..self.cursor);
                self.cursor = previous;
            }
            KeyCode::Delete => {
                self.text.drain(self.cursor..self.next_character());
            }
            KeyCode::Left => self.cursor = self.previous_character(),
            KeyCode::Right => self.cursor = self.next_character(),
            KeyCode::Home => self.cursor = self.line_start(),
            KeyCode::End => self.cursor = self.line_end(),
            KeyCode::Up | KeyCode::Down => self.move_line(key),
            _ => {}
        }
    }

    pub fn draw(
        &mut self,
        frame: &mut Frame<'_>,
        area: Rect,
        show_cursor: bool,
        relative_path: Option<&Path>,
    ) {
        let title = match (show_cursor, self.is_dirty()) {
            (true, true) => "Code [focus] [unsaved]",
            (true, false) => "Code [focus]",
            (false, true) => "Code [unsaved]",
            (false, false) => "Code",
        };
        let title = match relative_path {
            Some(path) => format!("{title} {}", path.display()),
            None => title.to_owned(),
        };
        let block = theme::panel(title, show_cursor);
        let inner = block.inner(area);
        let prefix = &self.text[..self.cursor];
        let row =
            u16::try_from(prefix.bytes().filter(|byte| *byte == b'\n').count()).unwrap_or(u16::MAX);
        let column = Line::from(prefix[self.line_start()..].replace('\t', "    ")).width();
        let column = u16::try_from(column).unwrap_or(u16::MAX);
        self.top = viewport_start(self.top, row, inner.height);
        self.left = viewport_start(self.left, column, inner.width);

        frame.render_widget(
            Paragraph::new(self.text.replace('\t', "    "))
                .block(block)
                .scroll((self.top, self.left)),
            area,
        );
        if show_cursor && !inner.is_empty() {
            frame.set_cursor_position((inner.x + (column - self.left), inner.y + (row - self.top)));
        }
    }

    fn insert(&mut self, text: &str) {
        self.text.insert_str(self.cursor, text);
        self.cursor += text.len();
    }

    fn previous_character(&self) -> usize {
        self.text[..self.cursor]
            .char_indices()
            .next_back()
            .map_or(0, |(index, _)| index)
    }

    fn next_character(&self) -> usize {
        self.cursor
            + self.text[self.cursor..]
                .chars()
                .next()
                .map_or(0, char::len_utf8)
    }

    fn line_start(&self) -> usize {
        self.text[..self.cursor]
            .rfind('\n')
            .map_or(0, |index| index + 1)
    }

    fn line_end(&self) -> usize {
        self.text[self.cursor..]
            .find('\n')
            .map_or(self.text.len(), |index| self.cursor + index)
    }

    fn move_line(&mut self, direction: KeyCode) {
        let start = self.line_start();
        let end = self.line_end();
        let column = self.text[start..self.cursor].chars().count();
        let (target_start, target_end) = match direction {
            KeyCode::Up if start > 0 => {
                let previous_end = start - 1;
                let previous_start = self.text[..previous_end]
                    .rfind('\n')
                    .map_or(0, |index| index + 1);
                (previous_start, previous_end)
            }
            KeyCode::Down if end < self.text.len() => {
                let next_start = end + 1;
                let next_end = self.text[next_start..]
                    .find('\n')
                    .map_or(self.text.len(), |index| next_start + index);
                (next_start, next_end)
            }
            _ => return,
        };
        self.cursor = self.text[target_start..target_end]
            .char_indices()
            .nth(column)
            .map_or(target_end, |(index, _)| target_start + index);
    }
}

fn viewport_start(current: u16, cursor: u16, length: u16) -> u16 {
    current
        .min(cursor)
        .max(cursor.saturating_sub(length.saturating_sub(1)))
}
