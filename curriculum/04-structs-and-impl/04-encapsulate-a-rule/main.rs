mod race {
    pub struct Runner {
        laps: u32,
    }

    impl Runner {
        pub fn new() -> Self {
            Self { laps: 0 }
        }

        pub fn finish_lap(&mut self) {
            self.laps += 1;
        }

        pub fn lap_count(&self) -> u32 {
            self.laps
        }
    }
}

fn main() {
    let mut runner = race::Runner::new();

    for _ in 0..3 {
        runner.finish_lap();
        println!("Laps: {}", runner.lap_count());
    }
}
