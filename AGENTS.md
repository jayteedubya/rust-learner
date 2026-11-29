# Repository Guidelines

## Project Structure

`rust-learner` is a platform for learning Rust. When adding the first Cargo package, place its manifest at `Cargo.toml` in the project root. Use `src/main.rs` for a runnable program and `src/lib.rs` when you have reusable code that merits a library. Keep related exercises together in clearly named modules. Put integration tests in `tests/` and keep any test fixtures alongside the tests that use them.

## Build, Test, and Development

Once a Cargo package exists, run these commands from the project root.

- `cargo check` checks types and compilation quickly during development.
- `cargo build` compiles a debug build.
- `cargo run` builds and runs the program when a binary target exists.
- `cargo test` runs the package’s tests, including applicable documentation tests.
- `cargo fmt --check` checks formatting. Run `cargo fmt` to apply it.
- `cargo clippy --all-targets` checks for common mistakes and suggests idiomatic Rust.

## Coding Style

Write code that a learner can follow from top to bottom. Use descriptive names and straightforward control flow. Prefer a few readable steps over a dense expression, and introduce abstractions when they make the surrounding code easier to understand. Use comments to explain why a choice matters, especially when it illustrates a Rust concept such as ownership or borrowing.

Use standard Rust formatting with four spaces for indentation and let `rustfmt` handle line wrapping. Use `snake_case` for modules, functions, and variables, `UpperCamelCase` for types and traits, and `SCREAMING_SNAKE_CASE` for constants. Choose names that describe the exercise or behavior, such as `word_count`.

## Testing

Use Rust’s built-in test framework. Keep unit tests in a `#[cfg(test)]` module near the implementation. Name tests after the behavior they verify, such as `returns_zero_for_empty_input`. For behavior changes, cover the usual case and any relevant edge cases. Run `cargo test` before submitting.

## Commits and Pull Requests

Suggest a concise, imperative Git commit message at the end of each turn.

Use short, imperative commit subjects, such as “Add word count exercise.” In pull requests, describe the change, how you verified it, and any related issue. If the change affects command-line output, include a short example.
