# Loop over a range

A `for` loop over `1..=4` visits 1, 2, 3, and 4. The `=` includes the upper bound.

Add a `for` loop before the print statement. In the loop body, add each number to `total` with `+=`.

Save with F2 and switch to Bash with Ctrl-].

    rustc main.rs -o lesson && ./lesson

Expect `Total: 10`.
