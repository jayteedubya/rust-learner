# Create and read a value with impl

An `impl` block holds behavior for a type. Call the associated function `Runner::new` on the type. Call `lap_count` on a runner. Its `&self` parameter borrows that runner.

Make `new` return a runner with zero laps. Make `lap_count` return the stored count.

Save and compile in Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Starting laps: 0` and `Recorded laps: 3`.
