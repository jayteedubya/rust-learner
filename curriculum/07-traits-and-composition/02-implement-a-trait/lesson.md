# Implement a shared behavior

Implement `Summary` for `Race` using `impl Summary for Race`. Return a string in the form `Race: <laps> laps`. The receiver `&self` gives the implementation borrowed access to its fields.

The starter reports E0599 because `Race` has no `summary` method yet.

Save with Ctrl-S. Press Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Maya` followed by `Race: 3 laps`.
