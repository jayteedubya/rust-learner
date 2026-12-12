use std::thread;

fn main() {
    let scores = vec![2, 3, 5];
    let worker = thread::spawn(|| scores.iter().sum::<u32>());
    let total = worker.join().expect("worker should finish");
    println!("Worker total: {total}");
}
