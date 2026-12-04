# Compile and run

`rustc` turns `main.rs` into a program. `main` is where the program starts.

Change the greeting to `Hello, learner!` and press F2 to save. Press Ctrl-] or F3 to focus Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Hello, learner!`. The `&&` runs the program only if compilation succeeds.
