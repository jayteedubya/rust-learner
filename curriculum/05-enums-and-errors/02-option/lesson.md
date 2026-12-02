# Handle a missing value with Option

`Option<u32>` holds either `Some(value)` or `None`. Zero is a valid value, so `Some(0)` and `None` are different cases.

In `label`, match on `score`. Use the value in the `Some` arm and return `No score` in the `None` arm.

Save with Ctrl-S and move to Bash with Ctrl-W then j.

    rustc main.rs -o lesson && ./lesson

Expect `Score: 8`, `Score: 0`, and `No score`.
