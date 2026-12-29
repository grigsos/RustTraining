//! Solution 01: `if` as an expression.

/// Under 6: 0. Otherwise 65 and over, or a student: 8. Everyone else: 12.
pub fn ticket_price(age: u32, is_student: bool) -> u32 {
    // The whole `if` chain is the last expression, so it is the return value.
    // Note: no semicolons after 0, 8 and 12.
    if age < 6 {
        0
    } else if age >= 65 || is_student {
        8
    } else {
        12
    }
}

/// "free" when the price is 0, otherwise "paid".
pub fn ticket_label(price: u32) -> &'static str {
    // Rust's version of `a if cond else b`. Both arms must have the same type.
    if price == 0 { "free" } else { "paid" }
}
