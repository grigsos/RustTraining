//! Exercise 01: numbers and casts.
//!
//! Goal: do a little arithmetic where the types do not match, and convert
//! between them on purpose. Rust never converts numbers for you.
//!
//! Python equivalent:
//!     average = total / count          # / always gives a float
//!     cents = round(dollars * 100)
//!     low = n % 256
//!
//! Run: cargo test --offline -p types-and-strings --test ex01

/// Average points per game, with decimals. `games` is never 0.
pub fn average(total: u32, games: u32) -> f64 {
    todo!()
}

/// Turns a price such as 19.99 into whole cents (1999), rounded to the nearest cent.
pub fn to_cents(dollars: f64) -> u64 {
    todo!()
}

/// The lowest 8 bits of `n`: the same as `n % 256` in Python.
pub fn low_byte(n: u32) -> u8 {
    todo!()
}
