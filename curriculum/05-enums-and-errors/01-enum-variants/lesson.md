# Model state with an enum

An enum value belongs to one variant. A variant can carry data, such as the lap count in `Running(u32)`.

Replace the wildcard arm with three arms. Return `Ready` for `Waiting`, `Laps: N` for `Running`, and `Finished` for `Finished`. Use `Running(laps)` to bind the count.

Save with Ctrl-S and use Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Ready`, `Laps: 2`, and `Finished`.
