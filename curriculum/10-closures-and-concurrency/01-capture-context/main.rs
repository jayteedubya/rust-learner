fn count_matching(scores: &[u32], predicate: impl Fn(u32) -> bool) -> usize {
    scores
        .iter()
        .copied()
        .filter(|&score| predicate(score))
        .count()
}

fn main() {
    let minimum = 60;
    let passing = count_matching(&[59, 60, 61], |_| true);
    println!("Threshold {minimum}: {passing}");
}
