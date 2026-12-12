use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rust_learner::lessons::discover;

struct ScratchDirectory(PathBuf);

impl ScratchDirectory {
    fn new() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "rust-learner-test-{}-{timestamp}-{id}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for ScratchDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture_units() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/units")
}

#[test]
fn discovers_lessons_in_directory_order() {
    let lessons = discover(&fixture_units()).unwrap();
    let names: Vec<_> = lessons.iter().map(|lesson| lesson.name.as_str()).collect();

    assert_eq!(names, ["01-hello", "02-numbers"]);
    assert_eq!(lessons[0].unit, "first-unit");
    assert!(
        fs::read_to_string(&lessons[0].markdown)
            .unwrap()
            .starts_with("# Hello")
    );
}

#[test]
fn reports_the_lesson_path_when_a_required_file_is_missing() {
    let units = ScratchDirectory::new();
    let incomplete = units.0.join("unit/incomplete");
    fs::create_dir_all(&incomplete).unwrap();

    let error = discover(&units.0).unwrap_err();

    assert!(error.to_string().contains("unit/incomplete"));
    assert!(error.to_string().contains("exactly one .md file"));
}

#[test]
fn reopening_preserves_edits_and_reset_only_restores_the_active_source() {
    let workspace = ScratchDirectory::new();
    let lessons = discover(&fixture_units()).unwrap();
    let first = lessons[0].open_workspace(&workspace.0).unwrap();
    let second = lessons[1].open_workspace(&workspace.0).unwrap();
    let starter_path = fixture_units().join("first-unit/01-hello/main.rs");
    let starter = fs::read_to_string(&starter_path).unwrap();

    assert_eq!(fs::read_to_string(&first).unwrap(), starter);
    fs::write(&first, "// learner edit").unwrap();
    fs::write(&second, "// another edit").unwrap();

    let reopened = discover(&fixture_units()).unwrap();
    let reopened_source = reopened[0].open_workspace(&workspace.0).unwrap();
    assert_eq!(reopened_source, first);
    assert_eq!(fs::read_to_string(&first).unwrap(), "// learner edit");

    reopened[0].reset_workspace(&workspace.0).unwrap();
    assert_eq!(fs::read_to_string(&first).unwrap(), starter);
    assert_eq!(fs::read_to_string(&second).unwrap(), "// another edit");
    assert_eq!(fs::read_to_string(&starter_path).unwrap(), starter);
}

#[test]
fn installs_a_unit_and_leaves_an_existing_unit_untouched() {
    let units = ScratchDirectory::new();
    let source = fixture_units().join("first-unit");
    let installed = rust_learner::lessons::install_unit(&source, &units.0).unwrap();
    let mut lessons = discover(&units.0).unwrap().into_iter();
    assert_eq!(installed, units.0.join("first-unit"));
    assert_eq!(lessons.len(), 2);

    let markdown = lessons.next().unwrap().markdown;
    fs::write(&markdown, "Existing lesson").unwrap();
    let error = rust_learner::lessons::install_unit(&source, &units.0).unwrap_err();

    assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read_to_string(markdown).unwrap(), "Existing lesson");
    assert_eq!(fs::read_dir(&units.0).unwrap().count(), 1);
}

#[test]
fn rejects_invalid_unit_content_without_leaving_a_partial_install() {
    let source = ScratchDirectory::new();
    let lesson = source.0.join("lesson");
    fs::create_dir(&lesson).unwrap();
    fs::write(lesson.join("lesson.md"), [0xff]).unwrap();
    fs::write(lesson.join("main.rs"), "fn main() {}").unwrap();

    let units = ScratchDirectory::new();
    let error = rust_learner::lessons::install_unit(&source.0, &units.0).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert!(discover(&units.0).unwrap().is_empty());
    assert_eq!(fs::read_dir(&units.0).unwrap().count(), 0);
}

#[test]
fn curriculum_tracks_keep_their_order_and_share_lesson_identity() {
    use rust_learner::curriculum::{Curriculum, Track};

    let root = ScratchDirectory::new();
    let fixtures = fixture_units().join("first-unit");
    let units = ["foundations", "accelerator", "shared"];
    for name in units {
        let source = root.0.join(name);
        let lesson = source.join("lesson");
        fs::create_dir_all(&lesson).unwrap();
        fs::copy(
            fixtures.join("01-hello/lesson.md"),
            lesson.join("lesson.md"),
        )
        .unwrap();
        fs::copy(fixtures.join("01-hello/main.rs"), lesson.join("main.rs")).unwrap();
    }
    fs::write(root.0.join("slow.track"), "foundations\nshared\n").unwrap();
    fs::write(root.0.join("fast.track"), "accelerator\nshared\n").unwrap();

    let curriculum = Curriculum::load(&root.0).unwrap();
    let slow = curriculum.lessons(Track::Slow);
    let fast = curriculum.lessons(Track::Fast);
    assert_eq!(
        slow.iter()
            .map(|lesson| lesson.unit.as_str())
            .collect::<Vec<_>>(),
        ["foundations", "shared"]
    );
    assert_eq!(
        fast.iter()
            .map(|lesson| lesson.unit.as_str())
            .collect::<Vec<_>>(),
        ["accelerator", "shared"]
    );
    assert!(std::ptr::eq(slow[1], fast[1]));
}

#[test]
fn curriculum_requires_both_tracks_and_rejects_invalid_unit_references() {
    use rust_learner::curriculum::Curriculum;

    let root = ScratchDirectory::new();
    fs::write(root.0.join("slow.track"), "intro").unwrap();
    let error = Curriculum::load(&root.0).err().unwrap();
    assert!(error.to_string().contains("fast.track"));

    for (fast_track, expected) in [
        ("", "list at least one"),
        ("../outside", "invalid unit directory"),
        ("fast\nfast", "duplicate unit"),
        ("missing", "missing or has no lessons"),
    ] {
        fs::write(root.0.join("fast.track"), fast_track).unwrap();
        let error = Curriculum::load(&root.0).err().unwrap();
        assert!(error.to_string().contains(expected));
    }
}

#[test]
fn cargo_lesson_install_preserves_project_files_and_resets_only_the_requested_file() {
    let source = ScratchDirectory::new();
    let unit = source.0.join("cargo-unit");
    let lesson = unit.join("lesson");
    let project = lesson.join("project");
    fs::create_dir_all(project.join("src")).unwrap();
    fs::create_dir_all(project.join("tests")).unwrap();
    fs::write(lesson.join("lesson.md"), "# Cargo").unwrap();
    fs::write(
        project.join("Cargo.toml.in"),
        "[package]\nname = \"example\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(project.join("src/main.rs"), "fn main() {}").unwrap();
    fs::write(project.join("tests/check.rs"), "// starter test").unwrap();

    let units = ScratchDirectory::new();
    let workspace = ScratchDirectory::new();
    rust_learner::lessons::install_unit(&unit, &units.0).unwrap();
    let lessons = discover(&units.0).unwrap();
    let lesson = &lessons[0];
    let (project, files) = lesson.workspace_files(&workspace.0).unwrap();
    assert_eq!(
        files,
        [
            project.join("src/main.rs"),
            project.join("Cargo.toml"),
            project.join("tests/check.rs"),
        ]
    );
    fs::write(&files[0], "// learner main").unwrap();
    fs::write(&files[2], "// learner test").unwrap();

    assert_eq!(lesson.workspace_files(&workspace.0).unwrap().1, files);
    lesson.reset_project_file(&project, &files[2]).unwrap();
    assert_eq!(fs::read_to_string(&files[0]).unwrap(), "// learner main");
    assert_eq!(fs::read_to_string(&files[2]).unwrap(), "// starter test");
}
