# Report a failure with Result

`parse::<u32>()` returns `Ok(number)` on success or `Err(error)` on failure. The caller can decide how to report the failure and continue.

Fill in the two arms in `report`. In the success arm, print the parsed value. In the error arm, print `Invalid count`.

Save with Ctrl-S and move to Bash with Ctrl-W then j.

    rustc main.rs -o lesson && ./lesson

Expect `Count: 7`, `Invalid count`, and `Count: 0`.
