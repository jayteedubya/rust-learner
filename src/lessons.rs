use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Lesson {
    pub unit: String,
    pub name: String,
    pub markdown: PathBuf,
    starter: PathBuf,
}

impl Lesson {
    pub fn starter_path(&self) -> &Path {
        &self.starter
    }

    pub fn open_workspace(&self, root: &Path) -> io::Result<PathBuf> {
        let directory = root.join(&self.unit).join(&self.name);
        fs::create_dir_all(&directory)?;

        let source = directory.join(self.starter.file_name().expect("starter has a filename"));
        let starter = fs::read(&self.starter)?;

        // Reserve the path without truncating a learner's existing work.
        match File::create_new(&source) {
            Ok(mut file) => {
                use std::io::Write;
                if let Err(error) = file.write_all(&starter) {
                    drop(file);
                    let _ = fs::remove_file(&source);
                    return Err(error);
                }
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists && source.is_file() => {}
            Err(error) => return Err(error),
        }

        Ok(source)
    }

    /// Restore the starter after the caller has confirmed the reset.
    pub fn reset_workspace(&self, root: &Path) -> io::Result<()> {
        let source = self.open_workspace(root)?;
        let starter = fs::read(&self.starter)?;
        fs::write(source, starter)
    }
}

pub fn discover(root: &Path) -> io::Result<Vec<Lesson>> {
    let mut lessons = Vec::new();

    for unit in child_directories(root)? {
        let unit_name = directory_name(&unit)?;
        for directory in child_directories(&unit)? {
            lessons.push(Lesson {
                unit: unit_name.clone(),
                name: directory_name(&directory)?,
                markdown: lesson_file(&directory, "md")?,
                starter: lesson_file(&directory, "rs")?,
            });
        }
    }

    Ok(lessons)
}

fn child_directories(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let mut directories = Vec::new();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            directories.push(entry.path());
        }
    }
    directories.sort();
    Ok(directories)
}

fn directory_name(path: &Path) -> io::Result<String> {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
        .ok_or_else(|| invalid_lesson(path, "expected a UTF-8 directory name"))
}

fn lesson_file(directory: &Path, extension: &str) -> io::Result<PathBuf> {
    let mut matches = Vec::new();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_file() && path.extension().is_some_and(|value| value == extension)
        {
            matches.push(path);
        }
    }

    match matches.pop() {
        Some(path) if matches.is_empty() => Ok(path),
        _ => Err(invalid_lesson(
            directory,
            &format!("expected exactly one .{extension} file"),
        )),
    }
}

fn invalid_lesson(path: &Path, reason: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{}: {reason}", path.display()),
    )
}
