fn passing_count(scores: &[u32]) -> u32 {
    // Count passing scores without taking ownership of the input.
    0
}

fn main() {
    println!("Boundary: {}", passing_count(&[59, 60, 61]));
    println!("Empty: {}", passing_count(&[]));
}
