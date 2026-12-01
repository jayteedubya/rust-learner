fn main() {
    let language = String::from("Rust");
    let length = byte_count(language);

    println!("{length}");
    println!("{language}");
}

fn byte_count(text: String) -> usize {
    text.len()
}
