fn main() {
    let mut greeting = String::from("Hello");
    let view = &greeting;

    greeting.push('!');
    println!("{view}");
    println!("{greeting}");
}
