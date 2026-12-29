//! Exercise 02: arrays and slices.
//!
//! Goal: work with a fixed-size array and with slices of it. `[i32; 7]` is
//! exactly seven numbers. A slice `&[i32]` is a view of any number of them,
//! without copying.
//!
//! Python equivalent (but a Python slice is a copy, a Rust slice is not):
//!
//! ```text
//! def total(values):
//!     result = 0
//!     for v in values:
//!         result += v
//!     return result
//!
//! def first_three(values):
//!     return values[:3]
//!
//! def weekend(week):
//!     return week[5:]
//!
//! def warmest_day(week):
//!     best = 0
//!     for i in range(1, len(week)):
//!         if week[i] > week[best]:
//!             best = i
//!     return (best, week[best])
//! ```
//!
//! Run: `cargo test --offline -p collections --test ex02`

/// The sum of all the values (use a `for` loop). An empty slice gives 0.
pub fn total(values: &[i32]) -> i32 {
    todo!()
}

/// The first three values, or all of them when there are fewer than three.
pub fn first_three(values: &[i32]) -> &[i32] {
    todo!()
}

/// The last two days of a week that starts on Monday.
pub fn weekend(week: &[i32; 7]) -> &[i32] {
    todo!()
}

/// `(index, temperature)` of the warmest day. On a tie, the earliest day wins.
/// Positions and lengths have the type `usize`.
pub fn warmest_day(week: &[i32; 7]) -> (usize, i32) {
    todo!()
}
