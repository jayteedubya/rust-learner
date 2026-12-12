# Store a borrowed field

Add a lifetime parameter to `Heading` and use it for the `text` field. Write `struct Heading<'a>` and give the field type `&'a str`. The heading's reference is valid only while its source text remains valid.

The starter reports E0106 because the field type needs a named lifetime.

Save with Ctrl-S. Press Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Heading: Race day`. The original `String` still belongs to `main`.
