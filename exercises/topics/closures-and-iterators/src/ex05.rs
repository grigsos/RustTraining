//! Exercise 05: write your own iterator.
//!
//! Goal: implement the `Iterator` trait. You write one method, `next`, which
//! returns `Some(value)` while there is more and `None` when finished. You
//! then get `map`, `filter`, `sum` and the rest for free.
//!
//! Python equivalent:
//!
//! ```text
//! def halvings(n):
//!     while n > 0:
//!         yield n
//!         n //= 2
//!
//! def halving_count(n):
//!     return sum(1 for _ in halvings(n))
//!
//! def odd_halvings(n):
//!     return [x for x in halvings(n) if x % 2 == 1]
//! ```
//!
//! Python's `yield` remembers where you were. In Rust you keep that state in a
//! struct yourself.
//!
//! Run: `cargo test --offline -p closures-and-iterators --test ex05`

/// Yields `n`, then `n / 2`, then half of that, and so on down to 1.
pub struct Halvings {
    /// The value to hand out next. 0 means finished.
    pub current: u32,
}

impl Halvings {
    pub fn new(n: u32) -> Self {
        Halvings { current: n }
    }
}

impl Iterator for Halvings {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        todo!()
    }
}

/// How many values `Halvings` produces for `n`. Use your iterator.
pub fn halving_count(n: u32) -> usize {
    todo!()
}

/// The odd values among the halvings of `n`, in order.
pub fn odd_halvings(n: u32) -> Vec<u32> {
    todo!()
}
