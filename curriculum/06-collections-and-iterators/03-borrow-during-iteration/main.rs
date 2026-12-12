fn main() {
    let names = vec![String::from("Maya"), String::from("Lee")];

    for name in names {
        println!("{name}");
    }

    println!("Names kept: {}", names.len());
}
