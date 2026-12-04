fn main() {
    let language = String::from("Rust");

    print_length(language);
    println!("{language}");
}

fn print_length(text: String) {
    println!("Length: {}", text.len());
}
