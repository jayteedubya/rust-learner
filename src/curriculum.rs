use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use crate::lessons::{self, Lesson};

#[derive(Clone, Copy)]
pub enum Track {
    Slow,
    Fast,
}

impl Track {
    fn filename(self) -> &'static str {
        match self {
            Self::Slow => "slow.track",
            Self::Fast => "fast.track",
        }
    }
}

/// Both tracks are validated together, even when the caller opens just one.
pub struct Curriculum {
    slow_units: Vec<String>,
    fast_units: Vec<String>,
    lessons: Vec<Lesson>,
}

impl Curriculum {
    pub fn load(root: &Path) -> io::Result<Self> {
        let curriculum = Self {
            slow_units: read_track(root, Track::Slow)?,
            fast_units: read_track(root, Track::Fast)?,
            lessons: lessons::discover(root)?,
        };

        let available: HashSet<_> = curriculum
            .lessons
            .iter()
            .map(|lesson| lesson.unit.as_str())
            .collect();
        for track in [Track::Slow, Track::Fast] {
            for unit in curriculum.units(track) {
                if !available.contains(unit.as_str()) {
                    return Err(invalid_track(
                        &root.join(track.filename()),
                        &format!("unit {unit:?} is missing or has no lessons"),
                    ));
                }
            }
        }
        Ok(curriculum)
    }

    pub fn lessons(&self, track: Track) -> Vec<&Lesson> {
        self.units(track)
            .iter()
            .flat_map(|unit| {
                self.lessons
                    .iter()
                    .filter(move |lesson| &lesson.unit == unit)
            })
            .collect()
    }

    fn units(&self, track: Track) -> &[String] {
        match track {
            Track::Slow => &self.slow_units,
            Track::Fast => &self.fast_units,
        }
    }
}

pub fn install(source: &Path, root: &Path) -> io::Result<PathBuf> {
    let source = source.canonicalize()?;
    let name = lessons::directory_name(&source)?;
    if !is_directory_name(Path::new(&name)) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid curriculum directory name",
        ));
    }
    let curriculum = Curriculum::load(&source)?;
    fs::create_dir_all(root)?;
    let staging = lessons::create_staging_directory(root)?;
    let destination = root.join(name);

    let result = (|| {
        let mut copied = HashSet::new();
        for track in [Track::Slow, Track::Fast] {
            let units = curriculum.units(track);
            for unit in units {
                if copied.insert(unit) {
                    lessons::install_unit(&source.join(unit), &staging)?;
                }
            }
            fs::write(
                staging.join(track.filename()),
                format!("{}\n", units.join("\n")),
            )?;
        }
        lessons::publish_directory(&staging, &destination)?;
        Ok(destination)
    })();

    if result.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    result
}

pub fn is_directory_name(path: &Path) -> bool {
    let mut components = path.components();
    matches!(
        (components.next(), components.next()),
        (Some(Component::Normal(name)), None)
            if name == path.as_os_str() && !name.as_encoded_bytes().starts_with(b".")
    )
}

fn read_track(root: &Path, track: Track) -> io::Result<Vec<String>> {
    let path = root.join(track.filename());
    let text = fs::read_to_string(&path)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))?;
    let mut units = Vec::new();
    let mut seen = HashSet::new();
    for name in text.lines().map(str::trim).filter(|name| !name.is_empty()) {
        if !is_directory_name(Path::new(name)) {
            return Err(invalid_track(
                &path,
                &format!("invalid unit directory {name:?}"),
            ));
        }
        if !seen.insert(name) {
            return Err(invalid_track(&path, &format!("duplicate unit {name:?}")));
        }
        units.push(name.to_owned());
    }
    if units.is_empty() {
        return Err(invalid_track(&path, "list at least one unit"));
    }
    Ok(units)
}

fn invalid_track(path: &Path, message: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{}: {message}", path.display()),
    )
}
