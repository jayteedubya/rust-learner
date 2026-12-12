# Test success and failure

Use F7 to find `src/lib.rs`. Add a unit test for a valid count such as `"3"`. Then find `tests/counts.rs` and add an integration test for malformed input. The integration test must call the public API through `checked_count::parse_count`.

In Bash run:

    cargo test --quiet
    cargo run --quiet

Expect both kinds of tests to pass and the program to print `Count: Ok(3)`. Check for `Err("invalid count")` in the integration test.
