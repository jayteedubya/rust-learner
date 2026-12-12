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
    project_files: Vec<PathBuf>,
}

impl Lesson {
    pub fn open_workspace(&self, root: &Path) -> io::Result<PathBuf> {
        let directory = root.join(&self.unit).join(&self.name);
        fs::create_dir_all(&directory)?;

        if !self.project_files.is_empty() {
            let project = directory.join("project");
            if !project.try_exists()? {
                let stage = create_staging_directory(&directory)?;
                let result = self.copy_project(&stage, true).and_then(|()| {
                    match fs::rename(&stage, &project) {
                        Ok(()) => Ok(()),
                        Err(_) if project.join("src/main.rs").is_file() => Ok(()),
                        Err(error) => Err(error),
                    }
                });
                if stage.exists() {
                    let _ = fs::remove_dir_all(&stage);
                }
                result?;
            }
            return Ok(project.join("src/main.rs"));
        }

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

    /// Return the shell directory and editable files, with the entry point first.
    pub fn workspace_files(&self, root: &Path) -> io::Result<(PathBuf, Vec<PathBuf>)> {
        let source = self.open_workspace(root)?;
        if self.project_files.is_empty() {
            let directory = source.parent().expect("workspace source has a parent");
            return Ok((directory.to_path_buf(), vec![source]));
        }

        let project = root.join(&self.unit).join(&self.name).join("project");
        let mut files = vec![source];
        files.extend(
            self.project_files
                .iter()
                .filter(|path| path.as_path() != Path::new("src/main.rs"))
                .filter(|path| {
                    path.extension().is_some_and(|extension| extension == "rs")
                        || workspace_path(path) == Path::new("Cargo.toml")
                })
                .map(|path| project.join(workspace_path(path))),
        );
        Ok((project, files))
    }

    pub fn reset_project_file(&self, project: &Path, file: &Path) -> io::Result<()> {
        let relative = file.strip_prefix(project).ok();
        let starter = self
            .project_files
            .iter()
            .find(|path| Some(workspace_path(path)) == relative)
            .ok_or_else(|| invalid_lesson(file, "file is outside the starter project"))?;
        fs::write(file, fs::read(self.starter.join(starter))?)
    }

    fn copy_project(&self, destination: &Path, workspace: bool) -> io::Result<()> {
        for relative in &self.project_files {
            let target = destination.join(if workspace {
                workspace_path(relative)
            } else {
                relative
            });
            fs::create_dir_all(target.parent().expect("project file has a parent"))?;
            fs::write(target, fs::read(self.starter.join(relative))?)?;
        }
        Ok(())
    }

    /// Restore the starter after the caller has confirmed the reset.
    pub fn reset_workspace(&self, root: &Path) -> io::Result<()> {
        let source = self.open_workspace(root)?;
        let starter = if self.project_files.is_empty() {
            self.starter.clone()
        } else {
            self.starter.join("src/main.rs")
        };
        fs::write(source, fs::read(starter)?)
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
            let directory = staging.join(&lesson.name);
            fs::create_dir(&directory)?;
            let markdown_name = lesson.markdown.file_name().expect("lesson has a filename");
            fs::write(
                directory.join(markdown_name),
                fs::read_to_string(&lesson.markdown)?,
            )?;
            if lesson.project_files.is_empty() {
                let filename = lesson
                    .starter
                    .file_name()
                    .expect("lesson source has a filename");
                fs::write(
                    directory.join(filename),
                    fs::read_to_string(&lesson.starter)?,
                )?;
            } else {
                lesson.copy_project(&directory.join("project"), false)?;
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
            let markdown = lesson_file(&directory, "md")?;
            let project = directory.join("project");
            let (starter, project_files) = match fs::symlink_metadata(&project) {
                Ok(metadata) if metadata.is_dir() => {
                    let mut files = Vec::new();
                    collect_project_files(&project, &project, &mut files)?;
                    files.sort();
                    let manifests = files
                        .iter()
                        .filter(|file| workspace_path(file) == Path::new("Cargo.toml"))
                        .count();
                    if manifests != 1 {
                        return Err(invalid_lesson(
                            &project,
                            "expected Cargo.toml or Cargo.toml.in",
                        ));
                    }
                    if !files.iter().any(|file| file == Path::new("src/main.rs")) {
                        return Err(invalid_lesson(&project, "missing src/main.rs"));
                    }
                    (project, files)
                }
                Ok(_) => return Err(invalid_lesson(&project, "expected a project directory")),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    (lesson_file(&directory, "rs")?, Vec::new())
                }
                Err(error) => return Err(error),
            };
            Ok(Lesson {
                unit: unit_name.clone(),
                name: directory_name(&directory)?,
                markdown,
                starter,
                project_files,
            })
        })
        .collect()
}

fn workspace_path(path: &Path) -> &Path {
    // The .in suffix keeps nested lesson projects in the published Cargo package.
    if path == Path::new("Cargo.toml.in") {
        Path::new("Cargo.toml")
    } else {
        path
    }
}

fn collect_project_files(
    root: &Path,
    directory: &Path,
    files: &mut Vec<PathBuf>,
) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            if !matches!(entry.file_name().to_str(), Some("target" | ".git")) {
                collect_project_files(root, &path, files)?;
            }
        } else if kind.is_file() {
            files.push(
                path.strip_prefix(root)
                    .expect("file is inside project")
                    .to_path_buf(),
            );
        } else {
            return Err(invalid_lesson(
                &path,
                "expected a regular project file or directory",
            ));
        }
    }
    Ok(())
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
