use task_tracker::{MemoryStore, Tracker};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut tracker = Tracker::open(MemoryStore::default())?;
    tracker.add("Draft lesson")?;
    tracker.complete("Draft lesson")?;
    tracker.save()?;

    for task in tracker.tasks() {
        let marker = if task.is_complete() { 'x' } else { ' ' };
        println!("[{marker}] {}", task.title());
    }
    Ok(())
}
