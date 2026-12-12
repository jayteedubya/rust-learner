mod totals;

pub fn total(values: &[u32]) -> u32 {
    // Delegate to the internal module.
    0
}

#[cfg(test)]
mod tests {
    use super::total;

    #[test]
    fn sums_all_values() {
        assert_eq!(total(&[2, 3, 5]), 10);
    }
}
