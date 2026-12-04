fn main() {
    let greeting = String::from("Hello");

    add_exclamation(&greeting);
    println!("{greeting}");
}

fn add_exclamation(text: &String) {
    text.push('!');
}
