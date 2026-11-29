use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::Block;

const BACKGROUND: Color = Color::Rgb(12, 24, 19);
const TEXT: Color = Color::Rgb(220, 240, 226);
const BORDER: Color = Color::Rgb(111, 155, 126);
const ACCENT: Color = Color::Rgb(139, 246, 166);
const FOOTER_BACKGROUND: Color = Color::Rgb(27, 55, 41);
const NOTICE: Color = Color::Rgb(255, 216, 138);

pub fn base() -> Style {
    Style::default().fg(TEXT).bg(BACKGROUND)
}

pub fn accent() -> Style {
    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
}

pub fn selection() -> Style {
    accent().fg(BACKGROUND).bg(ACCENT)
}

pub fn footer(notice: bool) -> Style {
    Style::default()
        .bg(FOOTER_BACKGROUND)
        .fg(if notice { NOTICE } else { TEXT })
}

pub fn panel<'a>(title: impl Into<Line<'a>>, focused: bool) -> Block<'a> {
    let border = if focused { ACCENT } else { BORDER };

    Block::bordered()
        .title(title)
        .title_style(accent())
        .border_style(Style::default().fg(border))
}
