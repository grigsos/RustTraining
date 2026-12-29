//! Exercise 02: integer overflow.
//!
//! Goal: integers have a fixed size, so say what should happen when a result
//! does not fit. Each function needs a different `checked_`, `saturating_` or
//! `wrapping_` method.
//!
//! Python equivalent (Python ints never overflow, so you write the limit yourself):
//!     volume = min(volume + step, 255)
//!     ticket = (ticket + 1) % 65536
//!
//! Run: cargo test --offline -p types-and-strings --test ex02

/// Adds points to a score. `None` (like Python's `None`) if the result does not fit.
pub fn add_score(score: u32, points: u32) -> Option<u32> {
    todo!()
}

/// Turns the volume up, stopping at the largest `u8` (255).
pub fn volume_up(volume: u8, step: u8) -> u8 {
    todo!()
}

/// The next ticket number. After 65535 the roll starts again at 0.
pub fn next_ticket(current: u16) -> u16 {
    todo!()
}

/// Price times quantity. If that does not fit in a `u32`, return 0.
pub fn order_total(price: u32, quantity: u32) -> u32 {
    todo!()
}
