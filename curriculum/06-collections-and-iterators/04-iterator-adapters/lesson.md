# Filter, transform, and sum records

`iter` borrows the records. `filter` keeps records for which a closure returns true. `map` turns each kept record into a new value, and `sum` consumes the iterator to calculate a total.

In `total_paid`, start with `orders.iter()`. Keep orders whose `paid` field is true, map each order to its `amount`, and sum the amounts. Use closures such as `|order| order.amount` to read a field.

Save with Ctrl-S. Press Ctrl-W then j for Bash.

    rustc main.rs -o lesson && ./lesson

Expect `Paid total: 12` and `Empty total: 0`.
