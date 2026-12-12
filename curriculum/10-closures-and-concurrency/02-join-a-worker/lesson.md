# Move work to a thread and join it

Use a `move` closure in `thread::spawn` so the worker owns the input vector. Inside the closure, sum the scores and return the total. `join` waits for the worker and yields its result.

The starter reports E0373 because the spawned closure borrows a value from `main`.

Save with Ctrl-S. Press Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Worker total: 10`.
