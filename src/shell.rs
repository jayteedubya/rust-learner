use std::collections::VecDeque;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::widgets::Paragraph;

use crate::shell_screen::Screen;
use crate::theme::{self, Accent};

// macOS loads /etc/bashrc through /etc/profile. Load it explicitly for this
// non-login shell, then load the user's Bash configuration in the same session.
const MACOS_BASH_RC: &str = r#"
if [ -r /etc/bashrc ]; then
    . /etc/bashrc
fi
if [ -n "${HOME:-}" ] && [ -r "$HOME/.bashrc" ]; then
    . "$HOME/.bashrc"
fi
"#;

pub struct Shell {
    master: Option<File>,
    child: Child,
    input: VecDeque<u8>,
    screen: Screen,
    size: (u16, u16),
}

impl Shell {
    pub fn start(directory: &Path, area: Rect) -> io::Result<Self> {
        let size = (area.width.max(1), area.height.max(1));
        let mut initial_size = window_size(size);
        let mut master = -1;
        let mut slave = -1;
        // openpty supplies two newly owned descriptors and copies the initial size.
        let result = unsafe {
            libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &raw mut initial_size,
            )
        };
        check(result)?;
        // Both descriptors were initialized by openpty and now belong to these Files.
        let (master, slave) = unsafe { (File::from_raw_fd(master), File::from_raw_fd(slave)) };
        for file in [&master, &slave] {
            check(unsafe { libc::fcntl(file.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) })?;
        }
        check(unsafe { libc::fcntl(master.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) })?;

        let mut command = Command::new("bash");
        if cfg!(target_os = "macos") {
            command.args([
                "-c",
                r#"exec "$BASH" --rcfile <(printf '%s\n' "$1") -i"#,
                "rust-learner",
                MACOS_BASH_RC,
            ]);
        } else {
            command.arg("-i");
        }
        command
            .current_dir(directory)
            .env("TERM", "xterm")
            .stdin(Stdio::from(slave.try_clone()?))
            .stdout(Stdio::from(slave.try_clone()?))
            .stderr(Stdio::from(slave));
        // The child has the PTY slave on stdin. Give Bash a controlling terminal for job control.
        unsafe {
            command.pre_exec(|| {
                check(libc::setsid())?;
                check(libc::ioctl(libc::STDIN_FILENO, libc::TIOCSCTTY as _, 0))
            });
        }
        Ok(Self {
            child: command.spawn()?,
            master: Some(master),
            input: VecDeque::new(),
            screen: Screen::new(size),
            size,
        })
    }

    pub fn is_open(&self) -> bool {
        self.master.is_some()
    }

    pub fn resize(&mut self, area: Rect) -> io::Result<bool> {
        let size = (area.width.max(1), area.height.max(1));
        if let Some(master) = &self.master
            && self.size != size
        {
            // ioctl reads a winsize from the pointer and signals the foreground process group.
            check(unsafe {
                libc::ioctl(master.as_raw_fd(), libc::TIOCSWINSZ, &window_size(size))
            })?;
            self.screen.resize(size);
            self.size = size;
            return Ok(true);
        }
        Ok(false)
    }

    pub fn tick(&mut self) -> io::Result<bool> {
        let Some(master) = &mut self.master else {
            return Ok(false);
        };
        let mut changed = false;
        if !self.input.is_empty() {
            match master.write(self.input.make_contiguous()) {
                Ok(count) => {
                    self.input.drain(..count);
                }
                Err(error)
                    if error.kind() == io::ErrorKind::WouldBlock
                        || error.raw_os_error() == Some(libc::EIO) => {}
                Err(error) => return Err(error),
            }
        }

        let mut buffer = [0; 8192];
        // Limit work per frame so a noisy program cannot starve keyboard handling.
        for _ in 0..8 {
            match master.read(&mut buffer) {
                Ok(0) => {
                    self.master = None;
                    changed = true;
                    break;
                }
                Ok(count) => {
                    self.screen.receive(&buffer[..count]);
                    changed = true;
                }
                Err(error) if error.raw_os_error() == Some(libc::EIO) => {
                    self.master = None;
                    changed = true;
                    break;
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
        let _ = self.child.try_wait()?;
        Ok(changed)
    }

    pub fn send_key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::ALT) {
            self.input.push_back(27);
        }
        if let KeyCode::Char(character) = key.code {
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                let upper = character.to_ascii_uppercase();
                if ('@'..='_').contains(&upper) {
                    self.input.push_back(upper as u8 - b'@');
                }
            } else {
                self.input
                    .extend(character.encode_utf8(&mut [0; 4]).as_bytes());
            }
            return;
        }

        let bytes: &[u8] = match key.code {
            KeyCode::Enter => b"\r",
            KeyCode::Tab => b"\t",
            KeyCode::Backspace => b"\x7f",
            KeyCode::Esc => b"\x1b",
            KeyCode::Up => b"\x1b[A",
            KeyCode::Down => b"\x1b[B",
            KeyCode::Right => b"\x1b[C",
            KeyCode::Left => b"\x1b[D",
            KeyCode::Home => b"\x1b[H",
            KeyCode::End => b"\x1b[F",
            KeyCode::Delete => b"\x1b[3~",
            KeyCode::PageUp => b"\x1b[5~",
            KeyCode::PageDown => b"\x1b[6~",
            _ => b"",
        };
        self.input.extend(bytes);
    }

    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect, focused: bool) {
        let title = match (self.is_open(), focused) {
            (true, true) => "Bash [focus]",
            (true, false) => "Bash",
            (false, _) => "Bash [exited]",
        };
        let block = theme::accented_panel(title, focused, Accent::Pink);
        let inner = block.inner(area);
        frame.render_widget(block, area);
        if !inner.is_empty() {
            frame.render_widget(Paragraph::new(self.screen.lines()), inner);
            if focused && self.is_open() {
                let (column, row) = self.screen.cursor();
                frame.set_cursor_position((
                    inner.x + column.min(inner.width - 1),
                    inner.y + row.min(inner.height - 1),
                ));
            }
        }
    }
}

impl Drop for Shell {
    fn drop(&mut self) {
        // Closing the master hangs up the controlling terminal and its foreground job.
        drop(self.master.take());
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn window_size((width, height): (u16, u16)) -> libc::winsize {
    libc::winsize {
        ws_row: height,
        ws_col: width,
        ws_xpixel: 0,
        ws_ypixel: 0,
    }
}

fn check(result: libc::c_int) -> io::Result<()> {
    if result == -1 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
