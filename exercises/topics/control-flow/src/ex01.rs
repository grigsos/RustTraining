//! Exercise 01: `if` as an expression.
//!
//! Goal: price a cinema ticket and describe it. In Rust, `if` produces a
//! value, so you rarely need a temporary variable or an early `return`.
//!
//! Python equivalent:
//!
//! ```text
//! def ticket_price(age, is_student):
//!     if age < 6:
//!         price = 0
//!     elif age >= 65 or is_student:
//!         price = 8
//!     else:
//!         price = 12
//!     return price
//!
//! def ticket_label(price):
//!     return "free" if price == 0 else "paid"
//! ```
//!
//! Run: `cargo test --offline -p control-flow --test ex01`

/// Under 6: 0. Otherwise 65 and over, or a student: 8. Everyone else: 12.
pub fn ticket_price(age: u32, is_student: bool) -> u32 {
    todo!()
}

/// "free" when the price is 0, otherwise "paid".
/// (`&'static str` means a piece of text written directly in the program.)
pub fn ticket_label(price: u32) -> &'static str {
    todo!()
}
