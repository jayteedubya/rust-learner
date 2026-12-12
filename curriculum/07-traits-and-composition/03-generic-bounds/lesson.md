# Call a trait method through a generic bound

Change `announce` to accept `&T`, with a bound `T: Summary`. Keep the body using `summary`. Each call can pick a different concrete `T`, while the bound tells the compiler which methods are available.

The starter reports E0308 because the parameter only accepts `&Run`.

Save with Ctrl-S. Press Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Now: Run` followed by `Now: Rest`.
