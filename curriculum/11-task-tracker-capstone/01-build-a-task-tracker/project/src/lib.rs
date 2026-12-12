use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    title: String,
    complete: bool,
}

impl Task {
    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn is_complete(&self) -> bool {
        self.complete
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TaskError {
    EmptyTitle,
    DuplicateTitle,
    MissingTask,
}

impl fmt::Display for TaskError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::EmptyTitle => "the title cannot be empty",
            Self::DuplicateTitle => "a task with that title already exists",
            Self::MissingTask => "no task has that title",
        };
        formatter.write_str(message)
    }
}

impl Error for TaskError {}

pub trait Storage {
    fn load(&self) -> io::Result<Vec<Task>>;
    fn save(&mut self, tasks: &[Task]) -> io::Result<()>;
}

#[derive(Default)]
pub struct MemoryStore {
    tasks: Vec<Task>,
}

impl Storage for MemoryStore {
    fn load(&self) -> io::Result<Vec<Task>> {
        Ok(self.tasks.clone())
    }

    fn save(&mut self, tasks: &[Task]) -> io::Result<()> {
        self.tasks = tasks.to_vec();
        Ok(())
    }
}

pub struct FileStore {
    path: PathBuf,
}

impl FileStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl Storage for FileStore {
    fn load(&self) -> io::Result<Vec<Task>> {
        match fs::read_to_string(&self.path) {
            Ok(contents) => contents.lines().map(decode_task).collect(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error),
        }
    }

    fn save(&mut self, tasks: &[Task]) -> io::Result<()> {
        todo!("encode the tasks and write them to the configured path")
    }
}

fn encode_tasks(tasks: &[Task]) -> io::Result<String> {
    let mut contents = String::new();
    for task in tasks {
        if task.title.contains(['\r', '\n']) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "task titles must fit on one line",
            ));
        }
        contents.push_str(if task.complete { "1\t" } else { "0\t" });
        contents.push_str(&task.title);
        contents.push('\n');
    }
    Ok(contents)
}

fn decode_task(line: &str) -> io::Result<Task> {
    let (complete, title) = match line.split_once('\t') {
        Some(("0", title)) => (false, title),
        Some(("1", title)) => (true, title),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid task record",
            ));
        }
    };
    if title.trim().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "empty task title",
        ));
    }
    Ok(Task {
        title: title.to_owned(),
        complete,
    })
}

pub struct Tracker<S> {
    storage: S,
    tasks: Vec<Task>,
}

impl<S: Storage> Tracker<S> {
    pub fn open(storage: S) -> io::Result<Self> {
        let tasks = storage.load()?;
        Ok(Self { storage, tasks })
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    pub fn add(&mut self, title: &str) -> Result<(), TaskError> {
        todo!("validate the title and append a new incomplete task")
    }

    pub fn complete(&mut self, title: &str) -> Result<(), TaskError> {
        todo!("mark the task complete or return MissingTask")
    }

    pub fn save(&mut self) -> io::Result<()> {
        todo!("save through the configured storage")
    }
}
