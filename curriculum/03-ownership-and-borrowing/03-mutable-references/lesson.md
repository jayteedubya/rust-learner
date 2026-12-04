# Borrow with a mutable reference

The starter reports E0596 because `push` needs mutable access. A function can take `&mut String` to edit a caller's string in place.

Make `greeting` mutable, pass `&mut greeting`, and change the parameter type to `&mut String`.

Save with F2 and switch to Bash with Ctrl-].

    rustc main.rs -o lesson && ./lesson

Expect `Hello!` from the caller.
