trait Summary {
    fn summary(&self) -> String;
}

struct Runner {
    name: String,
}

impl Summary for Runner {
    fn summary(&self) -> String {
        self.name.clone()
    }
}

struct Race {
    laps: u32,
}

// Implement Summary for Race here.

fn main() {
    let runner = Runner {
        name: String::from("Maya"),
    };
    let race = Race { laps: 3 };
    println!("{}", runner.summary());
    println!("{}", race.summary());
}
