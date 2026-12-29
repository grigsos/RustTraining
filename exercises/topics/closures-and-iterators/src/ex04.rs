//! Exercise 04: `enumerate` and `zip`.
//!
//! Goal: walk a list with its positions, or walk two lists side by side,
//! without indexing by hand.
//!
//! Python equivalent:
//!
//! ```text
//! def numbered(lines):
//!     return [f"{i}. {line}" for i, line in enumerate(lines, start=1)]
//!
//! def order_total(prices, quantities):
//!     return sum(p * q for p, q in zip(prices, quantities))
//!
//! def positions_of(items, wanted):
//!     return [i for i, x in enumerate(items) if x == wanted]
//!
//! def count_rises(values):
//!     return sum(1 for a, b in zip(values, values[1:]) if b > a)
//! ```
//!
//! Run: `cargo test --offline -p closures-and-iterators --test ex04`

/// Number the lines from 1: `"1. first"`, `"2. second"`, ...
pub fn numbered(lines: &[&str]) -> Vec<String> {
    todo!()
}

/// Sum of price times quantity, pair by pair. Stops at the shorter list.
pub fn order_total(prices: &[u32], quantities: &[u32]) -> u32 {
    todo!()
}

/// Every position (from 0) where `wanted` appears.
pub fn positions_of(items: &[&str], wanted: &str) -> Vec<usize> {
    todo!()
}

/// How many values are larger than the one just before them.
/// Hint: `.skip(1)` gives an iterator without the first item.
pub fn count_rises(values: &[i32]) -> usize {
    todo!()
}
