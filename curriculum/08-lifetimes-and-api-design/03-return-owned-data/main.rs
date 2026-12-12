fn borrowed_label(text: &str) -> &str {
    text.trim()
}

fn label(text: &str) -> &str {
    text
}

fn main() {
    let owned;
    {
        let source = String::from("Rust");
        println!("Borrowed: {}", borrowed_label(&source));
        owned = label(&source);
    }
    println!("Owned: {owned}");
}
