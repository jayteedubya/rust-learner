struct Runner {
    laps: u32,
}

impl Runner {
    fn new() -> Self {
        todo!("Create a runner with zero laps")
    }

    fn lap_count(&self) -> u32 {
        todo!("Read the stored lap count")
    }
}

fn main() {
    let starting = Runner::new();
    let recorded = Runner { laps: 3 };
    println!("Starting laps: {}", starting.lap_count());
    println!("Recorded laps: {}", recorded.lap_count());
}
