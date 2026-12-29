//! Exercise 01: your first functions.
//!
//! Goal: replace each `todo!()` with a function body.
//!
//! Python equivalent:
//!
//! ```text
//! def add(a: int, b: int) -> int:
//!     return a + b
//!
//! def square(n: int) -> int:
//!     return n * n
//!
//! def ticket(number: int, price: float) -> str:
//!     return f"Ticket #{number}: {price:.2f} EUR"
//! ```
//!
//! Run: `cargo test --offline -p basics --test ex01`

/// The sum of `a` and `b`.
pub fn add(a: i32, b: i32) -> i32 {
    todo!()
}

/// `n` multiplied by itself.
pub fn square(n: i32) -> i32 {
    todo!()
}

/// Text such as `Ticket #7: 12.50 EUR` (always two decimals).
pub fn ticket(number: u32, price: f64) -> String {
    todo!()
}
