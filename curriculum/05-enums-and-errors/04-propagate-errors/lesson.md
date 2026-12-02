# Propagate an error with ?

After a call that returns `Result`, `?` gives you the value inside `Ok` or returns early with the error.

`parse_count` converts a parsing failure into a short message. `checked_count` adds a rule for numbers that did parse.

In `checked_count`, replace the placeholder count with the result of `parse_count(input)?`. Leave the zero check in place so parsing and validation can report different failures.

Save with Ctrl-S and move to Bash with Ctrl-W then j.

    rustc main.rs -o lesson && ./lesson

Expect `Count: 3`, `Count must be positive`, and `Invalid count`.
