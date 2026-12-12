struct Order {
    amount: u32,
    paid: bool,
}

fn total_paid(orders: &[Order]) -> u32 {
    // Sum the amounts for paid orders.
    0
}

fn main() {
    let orders = [
        Order {
            amount: 7,
            paid: true,
        },
        Order {
            amount: 20,
            paid: false,
        },
        Order {
            amount: 5,
            paid: true,
        },
    ];

    println!("Paid total: {}", total_paid(&orders));
    println!("Empty total: {}", total_paid(&[]));
}
