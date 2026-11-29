use std::env;
use std::io::{self, IsTerminal};
use std::path::PathBuf;
use std::process::ExitCode;

use rust_learner::lessons;

mod editor;
mod shell;
mod shell_screen;
mod theme;
mod tui;

const USAGE: &str = "Usage: rust-learner [UNITS_DIRECTORY]
       rust-learner install-unit UNIT_DIRECTORY

Set RUST_LEARNER_UNITS to choose the units directory.
By default, use ./units if present, otherwise ~/.rust-learner/units.";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rust-learner: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let command = args.next();

    match command.as_deref().and_then(|value| value.to_str()) {
        Some("--help" | "-h") if args.next().is_none() => {
            println!("{USAGE}");
            return Ok(());
        }
        Some("install-unit") => {
            let source = args
                .next()
                .filter(|_| args.next().is_none())
                .ok_or_else(usage_error)?;
            let installed = lessons::install_unit(&PathBuf::from(source), &units_root()?)?;
            println!("Installed unit at {}", installed.display());
            return Ok(());
        }
        _ if args.next().is_some() => return Err(usage_error()),
        _ => {}
    }

    let root = match &command {
        Some(path) => PathBuf::from(path),
        None => units_root()?,
    };
    let available_lessons = match lessons::discover(&root) {
        Ok(lessons) => lessons,
        Err(error) if command.is_none() && error.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(error),
    };

    if io::stdin().is_terminal() && io::stdout().is_terminal() {
        return tui::run(&available_lessons);
    }

    if available_lessons.is_empty() {
        println!("No lessons found. Run rust-learner install-unit UNIT_DIRECTORY.");
    } else {
        for lesson in available_lessons {
            println!("{}/{}", lesson.unit, lesson.name);
        }
    }

    Ok(())
}

fn units_root() -> io::Result<PathBuf> {
    if let Some(root) = env::var_os("RUST_LEARNER_UNITS").filter(|root| !root.is_empty()) {
        return Ok(PathBuf::from(root));
    }

    let local = PathBuf::from("units");
    if local.is_dir() {
        return Ok(local);
    }

    env::home_dir()
        .map(|home| home.join(".rust-learner/units"))
        .ok_or_else(|| io::Error::other("Home directory unavailable. Set RUST_LEARNER_UNITS."))
}

fn usage_error() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, USAGE)
}
