//! Exercise 01: `From` and `Into`.
//!
//! Goal: convert between units of time. Implement `From` once and you get
//! `.into()` in the same direction for free.
//!
//! Python equivalent:
//!
//! ```text
//! class Seconds:
//!     def __init__(self, value):
//!         self.value = value
//!
//!     @classmethod
//!     def from_minutes(cls, m):
//!         return cls(m.value * 60)
//!
//!     @classmethod
//!     def from_hours(cls, h):
//!         return cls(h.value * 3600)
//!
//! def add_bonus(total, bonus):
//!     return total + bonus   # Python ints never overflow
//! ```
//!
//! Run: `cargo test --offline -p conversions --test ex01`

#[derive(Debug, PartialEq)]
pub struct Hours(pub u32);

#[derive(Debug, PartialEq)]
pub struct Minutes(pub u32);

/// Stored as `u64` so that large inputs do not overflow.
#[derive(Debug, PartialEq)]
pub struct Seconds(pub u64);

impl From<Minutes> for Seconds {
    fn from(m: Minutes) -> Self {
        todo!()
    }
}

impl From<Hours> for Seconds {
    fn from(h: Hours) -> Self {
        todo!()
    }
}

/// Add a small `u32` bonus to a big `u64` total.
/// Rust never widens a number silently: ask for it with `From` or `.into()`.
pub fn add_bonus(total: u64, bonus: u32) -> u64 {
    todo!()
}
