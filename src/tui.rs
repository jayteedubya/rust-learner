use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, fs, io};

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::widgets::{Block, List, ListState, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};

use rust_learner::curriculum::{Curriculum, Track};
use rust_learner::lessons::Lesson;

use crate::editor::Editor;
use crate::shell::Shell;
use crate::theme;

const MENU_ART: &str = r#"     _     _
    (o)___(o)
 \__/(_____)\__/
    /_/   \_\"#;

enum View {
    Menu,
    Preview(String),
    Lesson {
        markdown: String,
        editor: Editor,
        shell: Box<Shell>,
        shell_focused: bool,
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
            shell,
            shell_focused,
            ..
        } = &mut self.view
        {
            if is_focus_shortcut(key) {
                if !shell.is_open() {
                    **shell = start_shell(editor, shell_area)?;
                    *shell_focused = true;
                } else {
                    *shell_focused = !*shell_focused;
                }
                return Ok(false);
            }
            if *shell_focused && shell.is_open() {
                shell.send_key(key);
                return Ok(false);
            }
            *shell_focused = false;

            match key.code {
                KeyCode::Char('q') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    if editor.is_dirty() {
                        self.confirmation = Some(Confirmation::Quit);
                    } else {
                        return Ok(true);
                    }
                }
                KeyCode::Esc if editor.is_dirty() => self.confirmation = Some(Confirmation::Leave),
                KeyCode::Esc => self.view = View::Menu,
                KeyCode::F(2) => editor.save()?,
                KeyCode::F(4) => self.confirmation = Some(Confirmation::Reset),
                KeyCode::F(5) => self.text_width = self.text_width.saturating_sub(5).max(20),
                KeyCode::F(6) => self.text_width = (self.text_width + 5).min(80),
                _ if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                {
                    editor.edit(key.code);
                }
                _ => {}
            }
            return Ok(false);
        }

        match (&self.view, key.code) {
            (_, KeyCode::Char('q')) | (View::Menu, KeyCode::Esc) => return Ok(true),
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
                    self.view = View::Preview(fs::read_to_string(&self.lessons[index].markdown)?);
                }
            }
            (_, KeyCode::Enter) => {
                if let Some(index) = self.selection.selected() {
                    let lesson = self.lessons[index];
                    let markdown = fs::read_to_string(&lesson.markdown)?;
                    let editor = Editor::open(lesson.open_workspace(&self.workspace_root)?)?;
                    let shell = Box::new(start_shell(&editor, shell_area)?);
                    self.view = View::Lesson {
                        markdown,
                        editor,
                        shell,
                        shell_focused: false,
                    };
                }
            }
            (_, KeyCode::Esc) => self.view = View::Menu,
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
                    if let (Some(index), View::Lesson { editor, .. }) =
                        (self.selection.selected(), &mut self.view)
                    {
                        let lesson = self.lessons[index];
                        lesson.reset_workspace(&self.workspace_root)?;
                        *editor = Editor::open(lesson.open_workspace(&self.workspace_root)?)?;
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
                let menu_area = if body.width >= 40 && body.height >= 12 {
                    let [art, menu] =
                        Layout::vertical([Constraint::Length(5), Constraint::Min(0)]).areas(body);
                    frame.render_widget(
                        Paragraph::new(MENU_ART).centered().style(theme::accent()),
                        art,
                    );
                    menu
                } else {
                    body
                };
                let title = match self.curriculum {
                    Some((_, Track::Slow)) => "Rust Learner [Slow]",
                    Some((_, Track::Fast)) => "Rust Learner [Fast]",
                    None => "Rust Learner",
                };
                let block = theme::panel(title, true);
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
                        .highlight_style(theme::selection());
                    frame.render_stateful_widget(list, menu_area, &mut self.selection);
                }
                if self.curriculum.is_some() {
                    "Menu | ↑↓ Select · P Preview · Enter Open · T Track · Q Quit"
                } else {
                    "Menu | ↑↓ Select · P Preview · Enter Open · Q Quit"
                }
            }
            View::Preview(markdown) => {
                let preview = Paragraph::new(markdown.as_str())
                    .block(theme::panel(format!("Preview {lesson_name}"), true))
                    .wrap(Wrap { trim: false });
                frame.render_widget(preview, body);
                "Preview | Enter Open · Esc Menu · Q Quit"
            }
            View::Lesson {
                markdown,
                editor,
                shell,
                shell_focused,
            } => {
                let (upper, terminal) = lesson_areas(frame.area());
                let [lesson, code] = Layout::horizontal([
                    Percentage(self.text_width),
                    Percentage(100 - self.text_width),
                ])
                .areas(upper);
                frame.render_widget(
                    Paragraph::new(markdown.as_str())
                        .block(theme::panel(lesson_name, false))
                        .wrap(Wrap { trim: false }),
                    lesson,
                );
                let bash_active = *shell_focused && shell.is_open();
                editor.draw(frame, code, !bash_active && self.confirmation.is_none());
                shell.draw(frame, terminal, bash_active);
                if bash_active {
                    "Bash | F3 or Ctrl-] Editor"
                } else {
                    "Lesson | F2 Save · F3/Ctrl-] Bash · F4 Reset · F5/F6 Resize · Esc Menu · Ctrl-Q Quit"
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
        frame.render_widget(
            Paragraph::new(notice.unwrap_or(legend))
                .style(theme::footer(notice.is_some()))
                .wrap(Wrap { trim: true }),
            footer,
        );
    }
}

fn is_focus_shortcut(key: KeyEvent) -> bool {
    // Crossterm reports the legacy Ctrl-] byte as Ctrl-5.
    key.code == KeyCode::F(3)
        || (key.modifiers == KeyModifiers::CONTROL && matches!(key.code, KeyCode::Char(']' | '5')))
}

fn start_shell(editor: &Editor, area: Rect) -> io::Result<Shell> {
    let directory = editor
        .path()
        .parent()
        .ok_or_else(|| io::Error::other("Lesson source has no working directory"))?;
    Shell::start(directory, area)
}

fn view_areas(area: Rect) -> [Rect; 2] {
    let footer_height = match area.width {
        0..=29 => 4,
        30..=44 => 3,
        45..=84 => 2,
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
