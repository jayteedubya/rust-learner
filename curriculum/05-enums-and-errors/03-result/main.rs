fn report(input: &str) {
    match input.parse::<u32>() {
        Ok(count) => {
            // Print the parsed count.
        }
        Err(_error) => {
            // Report the invalid input.
        }
    }
}

fn main() {
    report("7");
    report("seven");
    report("0");
}
