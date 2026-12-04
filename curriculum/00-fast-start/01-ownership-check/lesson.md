# Ownership checkpoint

Compile the starter. E0382 means the call moved an owned value that the caller uses again.

Make the helper take `&str` and borrow the argument. Use the returned length in an `if` expression to print `Ready` when it is greater than zero, or `Empty` otherwise.

Save with F2. Use Ctrl-] to open Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Ready` then `Rust`. If borrowing is new to you, work through Ownership and Borrowing in the Slow track.
