# Store ordered values in a Vec

A `Vec` stores values in order and can grow. `push` adds a value at the end. Positions start at zero, and `get` returns `None` when a position is out of bounds.

Add 8 to `scores` with `push`, then add a line that prints `scores.get(2)` using `{:?}`. Keep the existing lookup at position 3 to see what an out-of-bounds lookup returns.

Save with Ctrl-S. Press Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `[3, 5, 8]`, `Some(8)`, and `None`.
