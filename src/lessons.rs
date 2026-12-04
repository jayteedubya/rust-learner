use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug)]
pub struct Lesson {
    pub unit: String,
    pub name: String,
    pub markdown: PathBuf,
    starter: PathBuf,
}

impl Lesson {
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
        if unit
            .file_name()
            .is_some_and(|name| name.as_encoded_bytes().starts_with(b"."))
        {
            continue;
        }
        lessons.extend(read_unit(&unit)?);
    }

    Ok(lessons)
}

pub fn install_unit(source: &Path, root: &Path) -> io::Result<PathBuf> {
    let source = source.canonicalize()?;
    let name = directory_name(&source)?;
    if name.starts_with('.') {
        return Err(invalid_lesson(
            &source,
            "unit names cannot start with a dot",
        ));
    }
    let lessons = read_unit(&source)?;
    if lessons.is_empty() {
        return Err(invalid_lesson(&source, "expected at least one lesson"));
    }

    fs::create_dir_all(root)?;
    let destination = root.join(&name);
    // Discovery skips staging directories while their lesson files are copied.
    let staging = create_staging_directory(root)?;

    let result = (|| {
        for lesson in lessons {
            let directory = staging.join(lesson.name);
            fs::create_dir(&directory)?;
            for file in [&lesson.markdown, &lesson.starter] {
                let contents = fs::read_to_string(file)?;
                let filename = file.file_name().expect("lesson file has a filename");
                fs::write(directory.join(filename), contents)?;
            }
        }

        publish_directory(&staging, &destination)?;
        Ok(destination)
    })();

    if result.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    result
}

pub(crate) fn publish_directory(staging: &Path, destination: &Path) -> io::Result<()> {
    // Reserve the destination exclusively, including when it is an empty directory.
    fs::create_dir(destination).map_err(|error| {
        if error.kind() == io::ErrorKind::AlreadyExists {
            io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("destination already exists at {}", destination.display()),
            )
        } else {
            error
        }
    })?;
    if let Err(error) = fs::rename(staging, destination) {
        let _ = fs::remove_dir(destination);
        return Err(error);
    }
    Ok(())
}

pub(crate) fn create_staging_directory(root: &Path) -> io::Result<PathBuf> {
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    loop {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let directory = root.join(format!(".install-{}-{id}", std::process::id()));
        match fs::create_dir(&directory) {
            Ok(()) => return Ok(directory),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
}

fn read_unit(unit: &Path) -> io::Result<Vec<Lesson>> {
    let unit_name = directory_name(unit)?;
    child_directories(unit)?
        .into_iter()
        .map(|directory| {
            Ok(Lesson {
                unit: unit_name.clone(),
                name: directory_name(&directory)?,
                markdown: lesson_file(&directory, "md")?,
                starter: lesson_file(&directory, "rs")?,
            })
        })
        .collect()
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

pub(crate) fn directory_name(path: &Path) -> io::Result<String> {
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
