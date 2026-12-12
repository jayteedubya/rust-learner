# Share a module across Cargo targets

This project has a library and a binary. Inside the library, the private `totals` module owns the calculation. Give callers a public entry point named `total` in `src/lib.rs` that delegates to `totals::sum`. Keep the helper `pub(crate)` so other crates go through the public API.

Press F7 in the editor to cycle files. Save before switching. Bash starts at the Cargo project root.

    cargo run --quiet
    cargo test --quiet

Expect `Total: 10` and a passing library test.
