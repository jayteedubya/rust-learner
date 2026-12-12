fn choose(first: &str, second: &str, use_first: bool) -> &str {
    if use_first { first } else { second }
}

fn main() {
    let first = String::from("trail");
    let second = String::from("road");
    println!("{}", choose(&first, &second, true));
    println!("{}", choose(&first, &second, false));
}
