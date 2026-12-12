# Compose types with fields

Give `Runner` a `log: LapLog` field. Initialize it in `main`, then make `Runner::finish_lap` delegate to `self.log.record()`. Composition lets Runner keep its own identity while reusing LapLog's behavior.

In `summary`, use `self.log.count` for the recorded count.

Save with Ctrl-S. Press Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Maya: 2`.
