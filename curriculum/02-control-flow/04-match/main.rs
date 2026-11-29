fn main() {
    println!("{}", response("start"));
    println!("{}", response("stop"));
    println!("{}", response("pause"));
}

fn response(command: &str) -> &str {
    match command {
        // Add the specific commands before the fallback.
        _ => "Unknown command",
    }
}
