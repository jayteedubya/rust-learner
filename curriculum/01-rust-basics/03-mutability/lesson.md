# Mutability

Press Ctrl-] to focus Bash and run this before editing.

    rustc main.rs -o lesson && ./lesson

Look for error `E0384`. Rust reports that `score` is immutable when the program tries to reassign it. Bindings are immutable by default.

Switch to the editor with Ctrl-], add `mut` after `let`, and save with F2. Return to Bash and repeat the command. Expect `Score: 3`.
