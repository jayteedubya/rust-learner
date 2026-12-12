# Tie a returned reference to its source

Give `choose` a lifetime parameter, then annotate both inputs and the return type with `&'a str`. The returned reference could point to either input, so the caller can only use it while both inputs are valid.

The starter reports E0106 because the signature does not say which input the result borrows.

Save with Ctrl-S. Press Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `trail` and `road` on separate lines.
