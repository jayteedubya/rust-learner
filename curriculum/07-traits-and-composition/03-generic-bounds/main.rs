trait Summary {
    fn summary(&self) -> &str;
}

struct Run;
struct Rest;

impl Summary for Run {
    fn summary(&self) -> &str {
        "Run"
    }
}

impl Summary for Rest {
    fn summary(&self) -> &str {
        "Rest"
    }
}

fn announce(item: &Run) {
    println!("Now: {}", item.summary());
}

fn main() {
    announce(&Run);
    announce(&Rest);
}
