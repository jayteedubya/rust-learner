# Enforce a rule through a public method

The `race` module keeps `laps` private. Callers use public methods to read and change it. Those methods can enforce a rule for every caller.

Make `finish_lap` increment the count only when it is below 2.

Save and compile in Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Laps: 1`, `Laps: 2`, and `Laps: 2`. The third attempt must leave the count unchanged.
