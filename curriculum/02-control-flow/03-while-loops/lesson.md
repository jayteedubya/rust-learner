# Loop while a condition holds

A `while` loop checks its condition before each iteration. Changing a binding in the loop body can make the condition become false.

While `remaining` is greater than zero, print it and subtract 1. Leave the `Done` message after the loop.

Save with F2 and switch to Bash with Ctrl-].

    rustc main.rs -o lesson && ./lesson

Expect `3`, `2`, `1`, and `Done` on separate lines.
