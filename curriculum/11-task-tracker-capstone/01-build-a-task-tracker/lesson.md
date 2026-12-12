# Capstone. Build a task tracker

Implement the four TODOs in `src/lib.rs`. Press F7 to cycle between the demo, manifest, library, and integration tests. Save with Ctrl-S before switching files. The public API and tests describe the behavior both tracks should reach.

1. **Add tasks.** Trim the title. Reject empty titles and duplicates. New tasks start incomplete.
2. **Complete tasks.** Borrow the matching task mutably and mark it complete. Return an error if the title is missing.
3. **Save and reload.** Pass the tracker’s private task list to its `Storage` backend. In `FileStore::save`, use the provided encoder and write the resulting string to the configured path. Run the file round-trip test.
4. **Extend the checks.** Add an integration test that injects a failing storage backend and checks that the tracker surfaces the error. Then add one test for behavior you consider important.

Suggested order: run `cargo test --quiet` first, implement one behavior, and run the relevant test by name before moving on.

    cargo test --quiet
    cargo run --quiet

The tests must pass. The demo should print `[x] Draft lesson`. Read `tests/tracker.rs` for the exact acceptance cases.
