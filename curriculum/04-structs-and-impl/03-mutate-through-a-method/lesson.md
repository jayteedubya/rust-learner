# Change state through a method

A method with `&mut self` can change the caller's value through a mutable borrow.

Implement `finish_lap` so each call increases the stored count by one. The caller needs a mutable binding to call it.

Save and compile in Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Laps: 0` before the calls and `Laps: 2` afterward.
