struct LapLog {
    count: u32,
}

impl LapLog {
    fn record(&mut self) {
        self.count += 1;
    }
}

struct Runner {
    name: String,
    // Store a LapLog here.
}

impl Runner {
    fn finish_lap(&mut self) {
        // Delegate to the lap log.
    }

    fn summary(&self) -> String {
        format!("{}: {}", self.name, 0)
    }
}

fn main() {
    let mut runner = Runner {
        name: String::from("Maya"),
    };
    runner.finish_lap();
    runner.finish_lap();
    println!("{}", runner.summary());
}
