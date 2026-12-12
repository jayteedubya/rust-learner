# Count by key with a HashMap

Choose a `Vec` when position matters. Choose a `HashMap` when you need to look up a value by key, such as a count by name.

In the first loop, use `counts.entry(name).or_insert(0)` to create a zero count if the name is new and get a mutable reference to the count. Add 1 through that reference with `*count += 1`.

Save with Ctrl-S. Press Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Maya: 2`, `Lee: 1`, and `Sam: 0`. Explicit lookups keep the output order predictable.
