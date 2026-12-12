# Borrow a collection while looping

Press Ctrl-W then j to focus Bash. Compile the starter.

    rustc main.rs -o lesson && ./lesson

Look for E0382. The loop moves `names`, so the final line cannot read the vector.

Return to the editor with Ctrl-W then l. Loop over `&names` to borrow each string. Save with Ctrl-S and run again.

Expect `Maya`, `Lee`, and then `Names kept: 2`.
