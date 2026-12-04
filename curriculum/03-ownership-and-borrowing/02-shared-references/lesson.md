# Borrow with a shared reference

A `String` parameter takes ownership. An `&str` parameter borrows text for reading.

Change the parameter type from `String` to `&str` and pass `&language`. This resolves E0382 and lets the caller still use `language`.

Save with F2 and switch to Bash with Ctrl-].

    rustc main.rs -o lesson && ./lesson

Expect `Length: 4` followed by `Rust`. The `len` method counts bytes.
