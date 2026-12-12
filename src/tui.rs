use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs, io};

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, List, ListState, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};

use rust_learner::curriculum::{Curriculum, Track};
use rust_learner::lessons::Lesson;

use crate::editor::Editor;
use crate::shell::Shell;
use crate::theme::{self, Accent};

const WORDMARK: &str = r#" ____  _   _ ____ _____
|  _ \| | | / ___|_   _|
|  _ <| |_| \___ \ | |
|_| \_\\___/|____/ |_|
"#;

const TERMINAL_ART: &str = r#"+-----------+
| >_        |
+-----------+"#;

const SLOW_ART: &str = r#"          __
       __|
    __|
 __|"#;

const FAST_ART: &str = r#"    /\
   /  \
  | () |
 /|    |\
/_+----+_\
    ^^"#;

const BOOK_ART: &str = r#"  ______   ______
 / ____ \ / ____ \
|  ----  |  ----  |
|  ----  |  ----  |
 \_______|_______/"#;

const LESSON_ART: &str = r#"[  < / >  ]
 \_______/"#;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pane {
    Read,
    Editor,
    Bash,
}

impl Pane {
    fn next(self) -> Self {
        match self {
            Self::Read => Self::Editor,
            Self::Editor => Self::Bash,
            Self::Bash => Self::Read,
        }
    }
}

enum View {
    Menu,
    Preview {
        markdown: String,
        scroll: u16,
    },
    Lesson {
        markdown: String,
        editor: Editor,
        files: Vec<PathBuf>,
        directory: PathBuf,
        active_file: usize,
        shell: Box<Shell>,
        pane: Pane,
        scroll: u16,
    },
}

enum Confirmation {
    Leave,
    Quit,
    Reset,
}

struct App<'a> {
    lessons: Vec<&'a Lesson>,
    curriculum: Option<(&'a Curriculum, Track)>,
    selection: ListState,
    view: View,
    text_width: u16,
    workspace_root: PathBuf,
    confirmation: Option<Confirmation>,
    error: Option<String>,
    pane_prefix: bool,
}

pub fn run(lessons: Vec<&Lesson>) -> io::Result<()> {
    launch(lessons, workspace_root()?, None)
}

pub fn run_curriculum(curriculum: &Curriculum, track: Track, root: &Path) -> io::Result<()> {
    let workspace = workspace_root()?
        .join(".curricula")
        .join(curriculum_scope(root));
    launch(
        curriculum.lessons(track),
        workspace,
        Some((curriculum, track)),
    )
}

fn launch<'a>(
    lessons: Vec<&'a Lesson>,
    workspace_root: PathBuf,
    curriculum: Option<(&'a Curriculum, Track)>,
) -> io::Result<()> {
    let selection = ListState::default().with_selected((!lessons.is_empty()).then_some(0));
    let mut app = App {
        lessons,
        curriculum,
        selection,
        view: View::Menu,
        text_width: 33,
        workspace_root,
        confirmation: None,
        error: None,
        pane_prefix: false,
    };

    ratatui::run(|terminal| app.run(terminal))
}

fn curriculum_scope(root: &Path) -> PathBuf {
    use std::path::Component;

    // A marker separates canonical path components from unit/lesson names.
    // The mirrored path keeps equally named curricula in separate workspaces.
    let mut scope = PathBuf::new();
    for component in root.components() {
        if let Component::Normal(name) = component {
            scope.push("root");
            scope.push(name);
        }
    }
    scope.join("lessons")
}

fn workspace_root() -> io::Result<PathBuf> {
    if let Some(root) = env::var_os("RUST_LEARNER_WORKSPACES").filter(|root| !root.is_empty()) {
        return Ok(PathBuf::from(root));
    }

    env::home_dir()
        .map(|home| home.join(".rust-learner/workspaces"))
        .ok_or_else(|| io::Error::other("Home directory unavailable. Set RUST_LEARNER_WORKSPACES."))
}

impl App<'_> {
    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        let mut redraw = true;
        loop {
            let size = terminal.size()?;
            let (_, shell_area) = lesson_areas(Rect::new(0, 0, size.width, size.height));
            let shell_inner = Block::bordered().inner(shell_area);
            if let View::Lesson { shell, .. } = &mut self.view {
                match shell.resize(shell_inner).and_then(|resized| {
                    shell.tick().map(|output_changed| resized || output_changed)
                }) {
                    Ok(changed) => redraw |= changed,
                    Err(error) => {
                        let message = format!("Bash: {error}");
                        redraw |= self.error.as_ref() != Some(&message);
                        self.error = Some(message);
                    }
                }
            }

            if redraw {
                terminal.draw(|frame| self.draw(frame))?;
                redraw = false;
            }
            let event_ready = if matches!(self.view, View::Lesson { .. }) {
                event::poll(Duration::from_millis(33))?
            } else {
                true
            };
            if event_ready {
                match event::read()? {
                    Event::Resize(..) => redraw = true,
                    Event::Key(key) if key.kind != KeyEventKind::Release => {
                        redraw = true;
                        self.error = None;
                        match self.handle_key(key, shell_inner) {
                            Ok(true) => return Ok(()),
                            Ok(false) => {}
                            Err(error) => self.error = Some(error.to_string()),
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn handle_key(&mut self, key: KeyEvent, shell_area: Rect) -> io::Result<bool> {
        if self.confirmation.is_some() {
            return self.confirm(key.code);
        }

        if let View::Lesson {
            editor,
            files,
            directory,
            active_file,
            shell,
            pane,
            scroll,
            ..
        } = &mut self.view
        {
            let destination = if std::mem::take(&mut self.pane_prefix) {
                match (key.code, key.modifiers) {
                    (KeyCode::Char('h'), KeyModifiers::NONE) => Some(Pane::Read),
                    (KeyCode::Char('j'), KeyModifiers::NONE) => Some(Pane::Bash),
                    (KeyCode::Char('k' | 'l'), KeyModifiers::NONE) => Some(Pane::Editor),
                    (KeyCode::Char('w'), KeyModifiers::NONE) => Some(pane.next()),
                    (KeyCode::Esc, _) => return Ok(false),
                    _ => {
                        if *pane == Pane::Bash && shell.is_open() {
                            // Relay the original Bash shortcut when no pane command follows.
                            shell
                                .send_key(KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL));
                            if !is_control(key, 'w') {
                                shell.send_key(key);
                            }
                        }
                        return Ok(false);
                    }
                }
            } else if is_control(key, 'w') {
                self.pane_prefix = true;
                return Ok(false);
            } else if is_control(key, ' ') {
                Some(pane.next())
            } else if is_bash_shortcut(key) {
                Some(if *pane == Pane::Bash && shell.is_open() {
                    Pane::Editor
                } else {
                    Pane::Bash
                })
            } else {
                None
            };

            if let Some(destination) = destination {
                if destination == Pane::Bash && !shell.is_open() {
                    **shell = Shell::start(directory, shell_area)?;
                }
                *pane = destination;
                return Ok(false);
            }

            if *pane == Pane::Bash {
                if shell.is_open() {
                    shell.send_key(key);
                } else if key.code == KeyCode::Enter {
                    **shell = Shell::start(directory, shell_area)?;
                }
                return Ok(false);
            }

            if *pane == Pane::Read && scroll_key(key, scroll) {
                return Ok(false);
            }

            match key.code {
                KeyCode::Char('q') if is_control(key, 'q') => {
                    if editor.is_dirty() {
                        self.confirmation = Some(Confirmation::Quit);
                    } else {
                        return Ok(true);
                    }
                }
                KeyCode::Esc if editor.is_dirty() => self.confirmation = Some(Confirmation::Leave),
                KeyCode::Esc => self.view = View::Menu,
                KeyCode::F(2) => editor.save()?,
                KeyCode::Char('s') if is_control(key, 's') => editor.save()?,
                KeyCode::F(7) if files.len() > 1 => {
                    if editor.is_dirty() {
                        self.error = Some("Save your edits before switching files.".into());
                    } else {
                        let next = (*active_file + 1) % files.len();
                        *editor = Editor::open(files[next].clone())?;
                        *active_file = next;
                        *pane = Pane::Editor;
                    }
                }
                KeyCode::F(4) => self.confirmation = Some(Confirmation::Reset),
                KeyCode::F(5) => self.text_width = self.text_width.saturating_sub(5).max(20),
                KeyCode::F(6) => self.text_width = (self.text_width + 5).min(80),
                _ if *pane == Pane::Editor
                    && !key
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                {
                    editor.edit(key.code);
                }
                _ => {}
            }
            return Ok(false);
        }

        if let View::Preview { scroll, .. } = &mut self.view
            && scroll_key(key, scroll)
        {
            return Ok(false);
        }

        match (&self.view, key.code) {
            (_, KeyCode::Char('q')) | (View::Menu, KeyCode::Esc) => return Ok(true),
            (View::Menu, KeyCode::Up | KeyCode::Char('k')) => {
                if let Some(index) = self.selection.selected() {
                    self.selection.select(Some(index.saturating_sub(1)));
                }
            }
            (View::Menu, KeyCode::Down | KeyCode::Char('j')) => {
                if let Some(index) = self.selection.selected() {
                    self.selection
                        .select(Some((index + 1).min(self.lessons.len() - 1)));
                }
            }
            (View::Menu, KeyCode::Char('t')) => {
                if let Some((curriculum, track)) = &mut self.curriculum {
                    *track = match track {
                        Track::Slow => Track::Fast,
                        Track::Fast => Track::Slow,
                    };
                    self.lessons = curriculum.lessons(*track);
                    self.selection = ListState::default().with_selected(Some(0));
                }
            }
            (View::Menu, KeyCode::Char('p')) => {
                if let Some(index) = self.selection.selected() {
                    self.view = View::Preview {
                        markdown: fs::read_to_string(&self.lessons[index].markdown)?,
                        scroll: 0,
                    };
                }
            }
            (_, KeyCode::Enter | KeyCode::Char('l')) => {
                if let Some(index) = self.selection.selected() {
                    let lesson = self.lessons[index];
                    let markdown = fs::read_to_string(&lesson.markdown)?;
                    let (directory, files) = lesson.workspace_files(&self.workspace_root)?;
                    let editor = Editor::open(files[0].clone())?;
                    let shell = Box::new(Shell::start(&directory, shell_area)?);
                    self.view = View::Lesson {
                        markdown,
                        editor,
                        files,
                        directory,
                        active_file: 0,
                        shell,
                        pane: Pane::Editor,
                        scroll: 0,
                    };
                }
            }
            (_, KeyCode::Esc | KeyCode::Char('h')) => self.view = View::Menu,
            _ => {}
        }
        Ok(false)
    }

    fn confirm(&mut self, key: KeyCode) -> io::Result<bool> {
        match key {
            KeyCode::Char('n') | KeyCode::Esc => self.confirmation = None,
            KeyCode::Char('y') => match self.confirmation.take() {
                Some(Confirmation::Leave) => self.view = View::Menu,
                Some(Confirmation::Quit) => return Ok(true),
                Some(Confirmation::Reset) => {
                    if let (
                        Some(index),
                        View::Lesson {
                            editor,
                            files,
                            directory,
                            ..
                        },
                    ) = (self.selection.selected(), &mut self.view)
                    {
                        let lesson = self.lessons[index];
                        if files.len() == 1 {
                            lesson.reset_workspace(&self.workspace_root)?;
                        } else {
                            lesson.reset_project_file(directory, editor.path())?;
                        }
                        *editor = Editor::open(editor.path().to_path_buf())?;
                    }
                }
                None => {}
            },
            _ => {}
        }
        Ok(false)
    }

    fn draw(&mut self, frame: &mut Frame<'_>) {
        use Constraint::Percentage;

        frame.render_widget(Block::default().style(theme::base()), frame.area());
        let [body, footer] = view_areas(frame.area());
        let lesson_name = self
            .selection
            .selected()
            .map(|index| {
                let lesson = self.lessons[index];
                format!("{}/{}", lesson.unit, lesson.name)
            })
            .unwrap_or_default();

        let legend = match &mut self.view {
            View::Menu => {
                let (title, illustration, accent) = match self.curriculum {
                    Some((_, Track::Slow)) => ("Rust Learner [Slow]", SLOW_ART, Accent::Lime),
                    Some((_, Track::Fast)) => ("Rust Learner [Fast]", FAST_ART, Accent::Pink),
                    None => ("Rust Learner", TERMINAL_ART, Accent::Cyan),
                };
                let menu_area = draw_menu_header(frame, body, illustration, accent);
                let block = theme::accented_panel(title, true, accent);
                if self.lessons.is_empty() {
                    let message = "No lessons found. Run rust-learner install-unit UNIT_DIRECTORY.";
                    frame.render_widget(
                        Paragraph::new(message)
                            .block(block)
                            .wrap(Wrap { trim: true }),
                        menu_area,
                    );
                } else {
                    let entries = self
                        .lessons
                        .iter()
                        .map(|lesson| format!("{}/{}", lesson.unit, lesson.name));
                    let list = List::new(entries)
                        .block(block)
                        .highlight_symbol("> ")
                        .highlight_style(accent.filled());
                    frame.render_stateful_widget(list, menu_area, &mut self.selection);
                }
                if self.curriculum.is_some() {
                    "Menu | j/k Select · P Preview · l/Enter Open · T Track · Q Quit"
                } else {
                    "Menu | j/k Select · P Preview · l/Enter Open · Q Quit"
                }
            }
            View::Preview { markdown, scroll } => {
                let preview_area = if body.width >= 78 && body.height >= 10 {
                    let [text, art] =
                        Layout::horizontal([Constraint::Min(0), Constraint::Length(24)])
                            .areas(body);
                    centered_art(frame, art, BOOK_ART, &[Accent::Cyan]);
                    text
                } else {
                    body
                };
                let block = theme::panel(format!("Preview {lesson_name}"), true);
                let inner = block.inner(preview_area);
                frame.render_widget(block, preview_area);
                draw_reading(frame, inner, markdown, scroll);
                "Preview | j/k Scroll · l/Enter Open · h/Esc Menu · Q Quit"
            }
            View::Lesson {
                markdown,
                editor,
                files,
                directory,
                active_file,
                shell,
                pane,
                scroll,
                ..
            } => {
                let (upper, terminal) = lesson_areas(frame.area());
                let [lesson, code] = Layout::horizontal([
                    Percentage(self.text_width),
                    Percentage(100 - self.text_width),
                ])
                .areas(upper);
                let reading = *pane == Pane::Read;
                let title = if reading {
                    format!("Read [focus] {lesson_name}")
                } else {
                    lesson_name
                };
                let block = theme::accented_panel(title, reading, Accent::Lime);
                let inner = block.inner(lesson);
                frame.render_widget(block, lesson);
                let content = if inner.width >= 34 && inner.height >= 27 {
                    let [art, content] =
                        Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(inner);
                    centered_art(frame, art, LESSON_ART, &[Accent::Lime]);
                    content
                } else {
                    inner
                };
                draw_reading(frame, content, markdown, scroll);
                let path = &files[*active_file];
                editor.draw(
                    frame,
                    code,
                    *pane == Pane::Editor && self.confirmation.is_none(),
                    (files.len() > 1).then(|| path.strip_prefix(directory).unwrap_or(path)),
                );
                shell.draw(frame, terminal, *pane == Pane::Bash);
                match *pane {
                    Pane::Read => "Read | Ctrl-Space Cycle · Ctrl-W Panes · j/k Scroll · Esc Menu",
                    Pane::Editor if files.len() > 1 => {
                        "Code | F7 Next file · Ctrl-S Save · F4 Reset file · Ctrl-W Panes · Esc Menu · Ctrl-Q Quit"
                    }
                    Pane::Editor => {
                        "Code | Ctrl-Space Cycle · Ctrl-W Panes · Ctrl-S/F2 Save · F4 Reset · F5/F6 Resize · Esc Menu · Ctrl-Q Quit"
                    }
                    Pane::Bash if shell.is_open() => {
                        "Bash | Ctrl-Space Cycle · Ctrl-W Panes · Ctrl-]/F3 Editor"
                    }
                    Pane::Bash => "Bash | Enter Restart · Ctrl-Space Cycle · Ctrl-W Panes",
                }
            }
        };

        let notice = match self.confirmation {
            Some(Confirmation::Leave | Confirmation::Quit) => {
                Some("Discard unsaved edits? Y Yes · N Cancel")
            }
            Some(Confirmation::Reset) => {
                Some("Restore starter and discard all edits? Y Yes · N Cancel")
            }
            None => self.error.as_deref(),
        };
        let accent = match &self.view {
            View::Menu => match self.curriculum {
                Some((_, Track::Slow)) => Accent::Lime,
                Some((_, Track::Fast)) => Accent::Pink,
                None => Accent::Cyan,
            },
            View::Lesson {
                pane: Pane::Read, ..
            } => Accent::Lime,
            View::Lesson {
                pane: Pane::Bash, ..
            } => Accent::Pink,
            _ => Accent::Cyan,
        };
        let footer_line = match notice {
            Some(message) => Line::raw(message),
            None if self.pane_prefix => hotkey_line(
                "Panes | h Read · l Code · j Bash · k Up · w Cycle · Esc Cancel",
                accent,
            ),
            None => hotkey_line(legend, accent),
        };
        frame.render_widget(
            Paragraph::new(footer_line)
                .style(theme::footer(notice.is_some()))
                .wrap(Wrap { trim: true }),
            footer,
        );
    }
}

fn draw_menu_header(frame: &mut Frame<'_>, body: Rect, illustration: &str, accent: Accent) -> Rect {
    if body.width < 42 || body.height < 15 {
        return body;
    }

    let [header, menu] = Layout::vertical([Constraint::Length(7), Constraint::Min(0)]).areas(body);
    if body.width >= 68 {
        let [wordmark, art] =
            Layout::horizontal([Constraint::Fill(2), Constraint::Fill(1)]).areas(header);
        centered_art(
            frame,
            wordmark,
            WORDMARK,
            &[Accent::Cyan, Accent::Pink, Accent::Lime],
        );
        centered_art(frame, art, illustration, &[accent]);
    } else {
        centered_art(
            frame,
            header,
            WORDMARK,
            &[Accent::Cyan, Accent::Pink, Accent::Lime],
        );
    }
    menu
}

fn centered_art(frame: &mut Frame<'_>, area: Rect, art: &str, accents: &[Accent]) {
    let height = art.lines().count() as u16;
    let width = art.lines().map(str::len).max().unwrap_or(0) as u16;
    let left = area.width.saturating_sub(width) / 2;
    let top = area.height.saturating_sub(height) / 2;
    let bounds = Rect::new(
        area.x + left,
        area.y + top,
        width.min(area.width),
        height.min(area.height),
    );
    let lines: Vec<_> = art
        .lines()
        .zip(accents.iter().cycle())
        .map(|(line, accent)| Line::styled(line, accent.style()))
        .collect();
    frame.render_widget(Paragraph::new(lines), bounds);
}

fn hotkey_line(legend: &str, accent: Accent) -> Line<'_> {
    let Some((view, shortcuts)) = legend.split_once(" | ") else {
        return Line::raw(legend);
    };
    let mut spans = vec![Span::styled(view, accent.filled()), Span::raw("  ")];
    for (index, shortcut) in shortcuts.split(" · ").enumerate() {
        if index > 0 {
            spans.push(Span::raw(" · "));
        }
        if let Some((key, action)) = shortcut.rsplit_once(' ') {
            spans.push(Span::styled(key, accent.style()));
            spans.push(Span::raw(" "));
            spans.push(Span::raw(action));
        } else {
            spans.push(Span::raw(shortcut));
        }
    }
    Line::from(spans)
}

fn draw_reading(frame: &mut Frame<'_>, area: Rect, markdown: &str, scroll: &mut u16) {
    if area.is_empty() {
        return;
    }
    let paragraph = Paragraph::new(markdown).wrap(Wrap { trim: false });
    if *scroll != 0 {
        let last_page = paragraph
            .line_count(area.width)
            .saturating_sub(usize::from(area.height));
        *scroll = (*scroll).min(u16::try_from(last_page).unwrap_or(u16::MAX));
    }
    frame.render_widget(paragraph.scroll((*scroll, 0)), area);
}

fn scroll_key(key: KeyEvent, scroll: &mut u16) -> bool {
    if key.modifiers != KeyModifiers::NONE {
        return false;
    }
    *scroll = match key.code {
        KeyCode::Char('j') | KeyCode::Down => scroll.saturating_add(1),
        KeyCode::Char('k') | KeyCode::Up => scroll.saturating_sub(1),
        KeyCode::PageDown => scroll.saturating_add(10),
        KeyCode::PageUp => scroll.saturating_sub(10),
        KeyCode::Home => 0,
        KeyCode::End => u16::MAX,
        _ => return false,
    };
    true
}

fn is_control(key: KeyEvent, character: char) -> bool {
    key.code == KeyCode::Char(character) && key.modifiers == KeyModifiers::CONTROL
}

fn is_bash_shortcut(key: KeyEvent) -> bool {
    // Crossterm reports the legacy Ctrl-] byte as Ctrl-5.
    key.code == KeyCode::F(3)
        || (key.modifiers == KeyModifiers::CONTROL && matches!(key.code, KeyCode::Char(']' | '5')))
}

fn view_areas(area: Rect) -> [Rect; 2] {
    let footer_height = match area.width {
        0..=29 => 4,
        30..=44 => 3,
        45..=105 => 2,
        _ => 1,
    };
    Layout::vertical([Constraint::Min(0), Constraint::Length(footer_height)]).areas(area)
}

fn lesson_areas(area: Rect) -> (Rect, Rect) {
    let [body, _] = view_areas(area);
    let [editor, shell] =
        Layout::vertical([Constraint::Min(0), Constraint::Percentage(30)]).areas(body);
    (editor, shell)
}
