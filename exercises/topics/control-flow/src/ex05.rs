//! Exercise 05: nested loops and labelled `break`.
//!
//! Goal: search two nested loops and leave BOTH as soon as you find an answer.
//! A plain `break` only leaves the inner loop. Name the outer one instead:
//! `'outer: for a in ... { ... break 'outer; ... }`
//!
//! Python equivalent (Python has no labels, so a function and `return` is used):
//!
//! ```text
//! def factor_pair(target, limit):
//!     for a in range(2, limit + 1):
//!         for b in range(a, limit + 1):
//!             if a * b == target:
//!                 return (a, b)
//!     return (0, 0)
//!
//! def first_sum_above(threshold):
//!     total = 0
//!     row = 1
//!     while True:
//!         for col in range(1, row + 1):
//!             total += col
//!             if total > threshold:
//!                 return (row, col)
//!         row += 1
//! ```
//!
//! Please use a labelled `break` rather than `return`: that is the practice.
//!
//! Run: `cargo test --offline -p control-flow --test ex05`

/// The first `(a, b)` with `2 <= a <= b <= limit` and `a * b == target`,
/// trying small `a` first. Gives `(0, 0)` when there is none.
pub fn factor_pair(target: u32, limit: u32) -> (u32, u32) {
    todo!()
}

/// Keep a running total while walking a triangle: row 1 is `1`, row 2 is
/// `1, 2`, row 3 is `1, 2, 3`, and so on. Return the `(row, col)` at which the
/// total first becomes greater than `threshold`.
pub fn first_sum_above(threshold: u32) -> (u32, u32) {
    todo!()
}
