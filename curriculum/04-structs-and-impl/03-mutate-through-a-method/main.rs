struct Runner {
    laps: u32,
}

impl Runner {
    fn finish_lap(&mut self) {
        // Increment this runner's lap count.
    }

    fn lap_count(&self) -> u32 {
        self.laps
    }
}

fn main() {
    let mut runner = Runner { laps: 0 };
    println!("Laps: {}", runner.lap_count());
    runner.finish_lap();
    runner.finish_lap();
    println!("Laps: {}", runner.lap_count());
}
