//! Solution 05: the coffee shop receipt.

/// Cents written as euros: 1205 becomes `12.05`.
pub fn euros(cents: u32) -> String {
    let whole = cents / 100;
    let part = cents % 100;
    format!("{whole}.{part:02}")
}

/// 10% off (rounded down) from 20.00 EUR upwards, otherwise nothing.
pub fn discount(subtotal: u32) -> u32 {
    if subtotal >= 2000 { subtotal / 10 } else { 0 }
}

/// Price after the discount, then the member reduction.
pub fn total(quantity: u32, unit_cents: u32, is_member: bool) -> u32 {
    let mut amount = quantity * unit_cents;
    amount -= discount(amount);
    // The check matters: a `u32` cannot go below zero.
    if is_member && amount >= 100 {
        amount -= 100;
    }
    amount
}

/// A line such as `2 x 2.50 = 5.00 EUR`.
pub fn receipt(quantity: u32, unit_cents: u32, is_member: bool) -> String {
    let due = total(quantity, unit_cents, is_member);
    // `{}` takes the arguments after the string, in order. Only plain
    // variable names can go inside the braces, not function calls.
    format!("{quantity} x {} = {} EUR", euros(unit_cents), euros(due))
}
