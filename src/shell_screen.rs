use ratatui::text::Line;
use unicode_width::UnicodeWidthChar;
use vtparse::{CollectingVTActor, CsiParam, VTAction, VTParser};

pub struct Screen {
    parser: VTParser,
    rows: Vec<Vec<String>>,
    width: usize,
    column: usize,
    row: usize,
}

impl Screen {
    pub fn new(size: (u16, u16)) -> Self {
        let mut screen = Self {
            parser: VTParser::new(),
            rows: Vec::new(),
            width: 0,
            column: 0,
            row: 0,
        };
        screen.resize(size);
        screen
    }

    pub fn resize(&mut self, (width, height): (u16, u16)) {
        let height = usize::from(height);
        let remove = self.row.saturating_sub(height - 1);
        if remove > 0 {
            self.rows.drain(..remove);
            self.row -= remove;
        }
        self.width = usize::from(width);
        self.rows.resize_with(height, Vec::new);
        for row in &mut self.rows {
            row.resize(self.width, " ".into());
        }
        self.column = self.column.min(self.width - 1);
    }

    pub fn cursor(&self) -> (u16, u16) {
        (self.column.min(self.width - 1) as u16, self.row as u16)
    }

    pub fn lines(&self) -> Vec<Line<'static>> {
        self.rows
            .iter()
            .map(|cells| Line::from(cells.concat()))
            .collect()
    }

    pub fn receive(&mut self, bytes: &[u8]) {
        let mut actions = CollectingVTActor::default();
        self.parser.parse(bytes, &mut actions);
        for action in actions.into_vec() {
            match action {
                VTAction::Print(character) => self.print(character),
                VTAction::ExecuteC0orC1(b'\r') => self.column = 0,
                VTAction::ExecuteC0orC1(b'\n' | 0x0b | 0x0c) => self.line_feed(),
                VTAction::ExecuteC0orC1(8) => self.column = self.column.saturating_sub(1),
                VTAction::ExecuteC0orC1(b'\t') => {
                    self.column = ((self.column / 8 + 1) * 8).min(self.width - 1)
                }
                VTAction::CsiDispatch { params, byte, .. } => self.control(&params, byte),
                _ => {}
            }
        }
    }

    fn print(&mut self, character: char) {
        let width = character.width().unwrap_or(0);
        if width == 0 {
            if let Some(cell) = self.rows[self.row][..self.column]
                .iter_mut()
                .rev()
                .find(|cell| !cell.is_empty())
            {
                cell.push(character);
            }
            return;
        }
        if width > self.width {
            return;
        }
        if self.column + width > self.width {
            self.column = 0;
            self.line_feed();
        }
        let row = &mut self.rows[self.row];
        for column in self.column..self.column + width {
            if row[column].is_empty() && column > 0 {
                row[column - 1] = " ".into();
            }
            if column + 1 < row.len() && row[column + 1].is_empty() {
                row[column + 1] = " ".into();
            }
        }
        row[self.column] = character.to_string();
        for cell in &mut row[self.column + 1..self.column + width] {
            cell.clear();
        }
        self.column += width;
    }

    fn line_feed(&mut self) {
        if self.row + 1 == self.rows.len() {
            self.rows.rotate_left(1);
            self.rows[self.row].fill(" ".into());
        } else {
            self.row += 1;
        }
    }

    fn control(&mut self, params: &[CsiParam], command: u8) {
        let mut values = params.iter().filter_map(CsiParam::as_integer);
        let first = values.next().unwrap_or(0).max(0) as usize;
        let distance = first.max(1);
        let column = self.column.min(self.width - 1);
        match command {
            b'A' => self.row = self.row.saturating_sub(distance),
            b'B' => self.row = self.row.saturating_add(distance).min(self.rows.len() - 1),
            b'C' => self.column = column.saturating_add(distance).min(self.width - 1),
            b'D' => self.column = column.saturating_sub(distance),
            b'G' => self.column = (distance - 1).min(self.width - 1),
            b'H' | b'f' => {
                self.row = (distance - 1).min(self.rows.len() - 1);
                let second = values.next().unwrap_or(1).max(1) as usize;
                self.column = (second - 1).min(self.width - 1);
            }
            b'J' if first == 2 || first == 3 => {
                for row in &mut self.rows {
                    row.fill(" ".into());
                }
            }
            b'J' if first == 0 => {
                self.rows[self.row][column..].fill(" ".into());
                for row in &mut self.rows[self.row + 1..] {
                    row.fill(" ".into());
                }
            }
            b'K' => match first {
                0 => self.rows[self.row][column..].fill(" ".into()),
                1 => self.rows[self.row][..=column].fill(" ".into()),
                2 => self.rows[self.row].fill(" ".into()),
                _ => {}
            },
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Screen;

    #[test]
    fn handles_utf8_and_erase_sequences_split_across_reads() {
        let mut screen = Screen::new((12, 2));
        screen.receive(b"caf\xc3");
        screen.receive(b"\xa9 stale\r\x1b[");
        screen.receive(b"2Kready");

        assert_eq!(screen.rows[0].concat().trim_end(), "ready");
        assert_eq!(screen.cursor(), (5, 0));
    }

    #[test]
    fn keeps_the_cursor_row_visible_after_shrinking() {
        let mut screen = Screen::new((10, 3));
        screen.receive(b"first\r\nsecond\r\nthird");
        screen.resize((6, 2));

        assert_eq!(screen.rows[0].concat(), "second");
        assert_eq!(screen.rows[1].concat().trim_end(), "third");
        assert_eq!(screen.cursor(), (5, 1));
    }
}
