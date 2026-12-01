use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::Block;

const BACKGROUND: Color = Color::Rgb(0, 0, 0);
const TEXT: Color = Color::Rgb(245, 245, 245);
const BORDER: Color = Color::Rgb(127, 127, 127);
const FOOTER_BACKGROUND: Color = Color::Rgb(24, 24, 24);
const NOTICE: Color = Color::Rgb(255, 205, 104);

#[derive(Clone, Copy)]
pub enum Accent {
    Cyan,
    Pink,
    Lime,
}

impl Accent {
    fn color(self) -> Color {
        match self {
            Self::Cyan => Color::Rgb(51, 226, 255),
            Self::Pink => Color::Rgb(255, 105, 202),
            Self::Lime => Color::Rgb(179, 255, 91),
        }
    }

    pub fn style(self) -> Style {
        Style::default()
            .fg(self.color())
            .add_modifier(Modifier::BOLD)
    }

    pub fn filled(self) -> Style {
        self.style().fg(BACKGROUND).bg(self.color())
    }
}

pub fn base() -> Style {
    Style::default().fg(TEXT).bg(BACKGROUND)
}

pub fn footer(notice: bool) -> Style {
    Style::default()
        .bg(FOOTER_BACKGROUND)
        .fg(if notice { NOTICE } else { TEXT })
}

pub fn panel<'a>(title: impl Into<Line<'a>>, focused: bool) -> Block<'a> {
    accented_panel(title, focused, Accent::Cyan)
}

pub fn accented_panel<'a>(title: impl Into<Line<'a>>, focused: bool, accent: Accent) -> Block<'a> {
    let border = if focused { accent.color() } else { BORDER };

    Block::bordered()
        .title(title)
        .title_style(if focused {
            accent.filled()
        } else {
            Style::default().fg(TEXT)
        })
        .border_style(Style::default().fg(border))
}
