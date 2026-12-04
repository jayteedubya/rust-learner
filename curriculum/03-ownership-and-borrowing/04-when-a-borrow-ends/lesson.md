# When a borrow ends

Press Ctrl-] to focus Bash and run:

    rustc main.rs -o lesson && ./lesson

Look for E0502. The mutation happens before the last use of the shared reference `view`.

Return to the editor with Ctrl-]. Move the line that prints `view` above `greeting.push` so the shared borrow ends before the mutation. Save with F2 and rerun in Bash.

Expect `Hello` and then `Hello!` on separate lines.
