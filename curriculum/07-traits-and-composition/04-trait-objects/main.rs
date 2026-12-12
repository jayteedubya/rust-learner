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

fn main() {
    let run = Run;
    let rest = Rest;
    let items: Vec<&Run> = vec![&run];
    for item in items {
        println!("{}", item.summary());
    }
}
