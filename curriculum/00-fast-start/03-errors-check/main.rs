fn parse_count(input: &str) -> Result<u32, &'static str> {
    input.parse().map_err(|_| "invalid count")
}

fn positive_count(input: &str) -> Result<u32, &'static str> {
    Ok(1)
}

fn main() {
    for input in ["4", "0", "four"] {
        println!("{:?}", positive_count(input));
    }
}
