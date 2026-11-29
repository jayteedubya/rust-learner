# Match a value

`match` checks patterns from top to bottom. The wildcard `_` matches any remaining value.

Add a `"start"` arm that returns `"Starting"` and a `"stop"` arm that returns `"Stopping"`. Put them above the wildcard.

Save with F2 and switch to Bash with Ctrl-].

    rustc main.rs -o lesson && ./lesson

Expect `Starting`, `Stopping`, and `Unknown command`.
