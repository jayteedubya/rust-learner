enum RaceState {
    Waiting,
    Running(u32),
    Finished,
}

fn describe(state: RaceState) -> String {
    match state {
        _ => String::from("Unknown state"),
    }
}

fn main() {
    println!("{}", describe(RaceState::Waiting));
    println!("{}", describe(RaceState::Running(2)));
    println!("{}", describe(RaceState::Finished));
}
