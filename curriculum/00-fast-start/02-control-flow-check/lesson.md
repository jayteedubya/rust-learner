# Control flow checkpoint

Make `passing_count` loop over the borrowed scores and count every value at least 60. Use `for &score in scores` to read each number by value. Return `count` as the final expression.

Save with Ctrl-S and use Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Boundary: 2` and `Empty: 0`. If the comparison or accumulator is unfamiliar, revisit Conditionals and Loop over a range in the Slow track.
