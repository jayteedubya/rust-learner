struct Heading {
    text: &str,
}

fn main() {
    let title = String::from("Race day");
    let heading = Heading { text: &title };
    println!("Heading: {}", heading.text);
}
