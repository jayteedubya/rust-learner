# Error propagation checkpoint

Replace the default count with `parse_count(input)?` so malformed input keeps its original error. Then reject zero with `Err("zero count")`. If `Result` or `?` feels unfamiliar, revisit Result and Propagate Errors in the shared Enums and Errors unit.

Save with Ctrl-S. Press Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Ok(4)`, `Err("zero count")`, and `Err("invalid count")`.
