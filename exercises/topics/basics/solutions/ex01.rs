//! Solution 01: your first functions.

/// The sum of `a` and `b`.
pub fn add(a: i32, b: i32) -> i32 {
    // No `return` and no semicolon: the last expression is the result.
    a + b
}

/// `n` multiplied by itself.
pub fn square(n: i32) -> i32 {
    n * n
}

/// Text such as `Ticket #7: 12.50 EUR` (always two decimals).
pub fn ticket(number: u32, price: f64) -> String {
    // `format!` works like an f-string, but returns the text instead of printing it.
    format!("Ticket #{number}: {price:.2} EUR")
}
