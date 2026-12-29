//! Exercise 02: `pub` or private, and `pub(crate)`.
//!
//! Goal: a small public API on top of private details. The two `pub fn` in
//! `cinema` are what outsiders may call. The price rules stay hidden.
//!
//! You write the hidden part: inside `cinema`, add a private module `rules`:
//!
//! - constants for the prices (in cents): child 600, adult 1000, senior 800
//! - a function that gives the price for one age:
//!   under 12 is a child, 65 and over is a senior, everyone else is an adult
//!
//! Mark what `cinema` needs from `rules` as `pub(crate)`. Without it, the
//! compiler says the item is private.
//!
//! Python equivalent (the `_` is only a polite request; Rust enforces it):
//!
//! ```text
//! def _price_for(age):
//!     if age < 12: return 600
//!     if age >= 65: return 800
//!     return 1000
//!
//! def price_cents(age):
//!     return _price_for(age)
//!
//! def group_total_cents(ages):
//!     total = sum(_price_for(a) for a in ages)
//!     return total * 9 // 10 if len(ages) >= 4 else total
//! ```
//!
//! Run: `cargo test --offline -p modules --test ex02`

pub mod cinema {
    // Write `mod rules { ... }` here (no `pub` in front of `mod`).

    /// The price of one ticket.
    pub fn price_cents(age: u32) -> u32 {
        todo!()
    }

    /// The sum of all tickets. Groups of 4 or more get 10% off the sum.
    pub fn group_total_cents(ages: &[u32]) -> u32 {
        todo!()
    }
}
