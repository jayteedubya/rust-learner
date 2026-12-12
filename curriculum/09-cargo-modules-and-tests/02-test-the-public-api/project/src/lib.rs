pub fn parse_count(input: &str) -> Result<u32, &'static str> {
    input.parse().map_err(|_| "invalid count")
}

#[cfg(test)]
mod tests {
    #[test]
    fn parses_a_valid_count() {
        // Replace this placeholder with an assertion against the public function.
        todo!("assert that 3 parses");
    }
}
