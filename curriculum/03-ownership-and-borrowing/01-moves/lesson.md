# Move a String

Assigning a `String` to a new binding moves ownership. Here, `greeting` owns the string after the assignment.

Press Ctrl-] to focus Bash and run:

    rustc main.rs -o lesson && ./lesson

Look for E0382 when the program tries to use `original` after the move.

Press Ctrl-] to return to the editor. Print `greeting` instead, save with F2, then return to Bash and rerun the command. Expect `Hello`.
