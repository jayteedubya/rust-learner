# Store different types behind a trait

A `Vec<T>` has one element type. Change `items` to a `Vec<&dyn Summary>` and include both references. The concrete types can differ because the vector holds references through the same trait interface.

Save with Ctrl-S. Press Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Run` followed by `Rest`. A generic `&T` works for a single concrete `T` per call, while `&dyn Summary` supports a mixed collection.
