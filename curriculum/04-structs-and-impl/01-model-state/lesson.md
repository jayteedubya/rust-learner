# Model state with a struct

A struct groups related values into a named type. Each field has its own name and type.

Add a `laps: u32` field to `Runner`. Initialize it to 3 when building the runner, then add a print statement for the lap count.

Save with F2 and focus Bash with Ctrl-].

    rustc main.rs -o lesson && ./lesson

Expect `Maya` and then `Laps: 3`.
