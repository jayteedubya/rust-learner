# Capture context in a closure

Replace the always-true predicate with a closure that compares each score to `minimum`. The closure borrows `minimum` from its surroundings, so the calling code can use it afterward.

Save with Ctrl-S. Press Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Threshold 60: 2`.
