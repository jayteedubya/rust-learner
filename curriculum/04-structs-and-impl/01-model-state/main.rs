struct Runner {
    name: String,
}

fn main() {
    let runner = Runner {
        name: String::from("Maya"),
    };

    println!("{}", runner.name);
}
