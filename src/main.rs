use std::env;
use std::io::{self, IsTerminal};
use std::path::PathBuf;
use std::process::ExitCode;

use rust_learner::curriculum::{self, Curriculum, Track};
use rust_learner::lessons::{self, Lesson};

mod editor;
mod shell;
mod shell_screen;
mod theme;
mod tui;

const USAGE: &str = "Usage: rust-learner [UNITS_DIRECTORY]
       rust-learner install-unit UNIT_DIRECTORY
       rust-learner install-curriculum CURRICULUM_DIRECTORY
       rust-learner curriculum DIRECTORY_OR_INSTALLED_NAME [slow|fast]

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
        Some("install-curriculum") => {
            let source = args
                .next()
                .filter(|_| args.next().is_none())
                .ok_or_else(usage_error)?;
            let installed = curriculum::install(&PathBuf::from(source), &curricula_root()?)?;
            println!("Installed curriculum at {}", installed.display());
            return Ok(());
        }
        Some("curriculum") => {
            let root = args.next().map(PathBuf::from).ok_or_else(usage_error)?;
            let track = match args.next() {
                None => Track::Slow,
                Some(track) if track == "slow" => Track::Slow,
                Some(track) if track == "fast" => Track::Fast,
                Some(_) => return Err(usage_error()),
            };
            if args.next().is_some() {
                return Err(usage_error());
            }
            let root = if !root.exists() && curriculum::is_directory_name(&root) {
                curricula_root()?.join(root)
            } else {
                root
            };
            let curriculum = Curriculum::load(&root)?;
            if io::stdin().is_terminal() && io::stdout().is_terminal() {
                return tui::run_curriculum(&curriculum, track, &root.canonicalize()?);
            }
            return list_lessons(&curriculum.lessons(track));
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

    let available_lessons: Vec<_> = available_lessons.iter().collect();
    if io::stdin().is_terminal() && io::stdout().is_terminal() {
        return tui::run(available_lessons);
    }
    list_lessons(&available_lessons)
}

fn list_lessons(available_lessons: &[&Lesson]) -> io::Result<()> {
    if available_lessons.is_empty() {
        println!("No lessons found. Run rust-learner install-unit UNIT_DIRECTORY.");
    } else {
        for lesson in available_lessons {
            println!("{}/{}", lesson.unit, lesson.name);
        }
    }

    Ok(())
}

fn curricula_root() -> io::Result<PathBuf> {
    Ok(units_root()?.join(".curricula"))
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
