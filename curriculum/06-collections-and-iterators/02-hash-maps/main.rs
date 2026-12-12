use std::collections::HashMap;

fn main() {
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for name in ["Maya", "Lee", "Maya"] {
        // Increment the count for this name.
    }

    for name in ["Maya", "Lee", "Sam"] {
        let count = counts.get(name).copied().unwrap_or(0);
        println!("{name}: {count}");
    }
}
