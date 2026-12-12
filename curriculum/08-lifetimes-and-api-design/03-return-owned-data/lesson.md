# Choose an owned return value

Change `label` to return a `String` and return `text.to_owned()`. This API hands the caller an owned value it can keep after the original text is dropped. Keep `borrowed_label` as a borrowed API for callers that can reuse the original text.

The starter reports E0597 because the original string drops before the final print.

Save with Ctrl-S. Press Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Borrowed: Rust` followed by `Owned: Rust`.
