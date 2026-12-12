use std::fs;
use std::io;
use task_tracker::{FileStore, MemoryStore, Storage, Task, TaskError, Tracker};

#[test]
fn validates_titles_and_completes_a_task() {
    let mut tracker = Tracker::open(MemoryStore::default()).unwrap();
    assert_eq!(tracker.add("   "), Err(TaskError::EmptyTitle));
    tracker.add("  Draft lesson  ").unwrap();
    assert_eq!(tracker.add("Draft lesson"), Err(TaskError::DuplicateTitle));
    assert!(!tracker.tasks()[0].is_complete());
    assert_eq!(tracker.complete("missing"), Err(TaskError::MissingTask));
    tracker.complete("Draft lesson").unwrap();
    assert_eq!(tracker.tasks()[0].title(), "Draft lesson");
    assert!(tracker.tasks()[0].is_complete());
}

#[test]
fn reloads_completed_tasks_from_file_storage() {
    let path = std::env::temp_dir().join(format!("rust-learner-capstone-{}", std::process::id()));
    let mut tracker = Tracker::open(FileStore::new(path.clone())).unwrap();
    tracker.add("Draft lesson").unwrap();
    tracker.complete("Draft lesson").unwrap();
    tracker.save().unwrap();

    let reloaded = Tracker::open(FileStore::new(path.clone())).unwrap();
    let _ = fs::remove_file(path);
    assert_eq!(reloaded.tasks(), tracker.tasks());
}

struct UnwritableStore;

impl Storage for UnwritableStore {
    fn load(&self) -> io::Result<Vec<Task>> {
        Ok(Vec::new())
    }

    fn save(&mut self, _tasks: &[Task]) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "write denied",
        ))
    }
}

#[test]
fn reports_storage_errors() {
    // Use UnwritableStore to check the error returned by Tracker::save.
    todo!("assert on ErrorKind::PermissionDenied");
}
