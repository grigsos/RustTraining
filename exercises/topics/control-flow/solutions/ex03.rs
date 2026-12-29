//! Solution 03: `loop`, `break` with a value, and expression blocks.

/// The smallest power of two that is at least `n`.
pub fn next_power_of_two(n: u32) -> u32 {
    let mut p = 1;
    // The loop is the last expression of the function, so the value given to
    // `break` is returned. Only `loop` can do this; `while` and `for` cannot.
    loop {
        if p >= n {
            break p;
        }
        p *= 2;
    }
}

/// Discount first, then delivery.
pub fn bill_cents(subtotal: u32) -> u32 {
    // A block is a value: its last line, without a semicolon.
    // `discount` exists only inside the braces.
    let after = {
        let discount = if subtotal >= 5000 { subtotal / 10 } else { 0 };
        subtotal - discount
    };
    let delivery = if after >= 3000 { 0 } else { 400 };
    after + delivery
}
