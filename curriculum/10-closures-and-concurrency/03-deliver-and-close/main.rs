use std::{sync::mpsc, thread};

fn main() {
    let (sender, receiver) = mpsc::channel::<u32>();
    let worker = thread::spawn(move || {
        for value in [1, 2, 3] {
            // Send the doubled value or stop if the receiver is gone.
        }
        drop(sender);
    });

    let received: Vec<_> = receiver.iter().collect();
    worker.join().expect("worker should finish");
    println!("Received: {received:?}");
    println!("Worker stopped");
}
