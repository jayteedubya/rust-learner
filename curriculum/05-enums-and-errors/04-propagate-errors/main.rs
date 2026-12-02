fn parse_count(input: &str) -> Result<u32, &'static str> {
    input.parse::<u32>().map_err(|_| "Invalid count")
}

fn checked_count(input: &str) -> Result<u32, &'static str> {
    let count = 1;

    if count == 0 {
        return Err("Count must be positive");
    }

    Ok(count)
}

fn main() {
    for input in ["3", "0", "three"] {
        match checked_count(input) {
            Ok(count) => println!("Count: {count}"),
            Err(message) => println!("{message}"),
        }
    }
}
