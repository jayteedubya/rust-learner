fn label(score: Option<u32>) -> String {
    // Return a label for both the present and absent cases.
    String::from("No score")
}

fn main() {
    println!("{}", label(Some(8)));
    println!("{}", label(Some(0)));
    println!("{}", label(None));
}
