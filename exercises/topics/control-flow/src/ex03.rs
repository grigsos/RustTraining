//! Exercise 03: `loop`, `break` with a value, and expression blocks.
//!
//! Goal: use `loop` to search for numbers, and hand the answer out of the loop
//! with `break value`. Then compute a bill using `{ ... }` blocks as values.
//!
//! Python equivalent:
//!
//! ```text
//! def next_power_of_two(n):
//!     p = 1
//!     while True:
//!         if p >= n:
//!             return p
//!         p *= 2
//!
//! def bill_cents(subtotal):
//!     discount = subtotal // 10 if subtotal >= 5000 else 0
//!     after = subtotal - discount
//!     delivery = 0 if after >= 3000 else 400
//!     return after + delivery
//! ```
//!
//! Run: `cargo test --offline -p control-flow --test ex03`

/// The smallest power of two (1, 2, 4, 8, ...) that is at least `n`.
/// Make the value of a `loop` your result: `loop { ... break p; ... }`
pub fn next_power_of_two(n: u32) -> u32 {
    todo!()
}

/// All amounts are in cents. Orders of 5000 or more get 10% off. Then, if the
/// discounted amount is under 3000, add 400 for delivery.
pub fn bill_cents(subtotal: u32) -> u32 {
    todo!()
}
