use std::env;
use std::io::{self, IsTerminal};
use std::path::PathBuf;

use rust_learner::lessons;

mod editor;
mod shell;
mod shell_screen;
mod tui;

fn main() -> io::Result<()> {
    let requested_root = env::args_os().nth(1);
    let root = requested_root
        .as_ref()
        .map_or_else(|| PathBuf::from("units"), PathBuf::from);

    let available_lessons = match lessons::discover(&root) {
        Ok(lessons) => lessons,
        Err(error) if requested_root.is_none() && error.kind() == io::ErrorKind::NotFound => {
            Vec::new()
        }
        Err(error) => return Err(error),
    };

    if io::stdin().is_terminal() && io::stdout().is_terminal() {
        return tui::run(&available_lessons);
    }

    if available_lessons.is_empty() {
        println!("No lessons found. Add units to ./units or pass a units directory.");
    } else {
        for lesson in available_lessons {
            println!("{}/{}", lesson.unit, lesson.name);
        }
    }

    Ok(())
}
