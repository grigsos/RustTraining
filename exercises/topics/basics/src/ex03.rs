//! Exercise 03: integers and floats.
//!
//! Goal: do arithmetic with whole numbers and decimals. Rust never mixes
//! them for you: convert with `as`.
//!
//! Python equivalent:
//!
//! ```text
//! def full_boxes(eggs: int) -> int:
//!     return eggs // 6
//!
//! def loose_eggs(eggs: int) -> int:
//!     return eggs % 6
//!
//! def average(a: int, b: int, c: int) -> float:
//!     return (a + b + c) / 3
//!
//! def clock(seconds: int) -> str:
//!     return f"{seconds // 60:02}:{seconds % 60:02}"
//! ```
//!
//! Run: `cargo test --offline -p basics --test ex03`

/// How many boxes of 6 can be filled completely.
pub fn full_boxes(eggs: u32) -> u32 {
    todo!()
}

/// How many eggs are left after filling the boxes.
pub fn loose_eggs(eggs: u32) -> u32 {
    todo!()
}

/// The average of three whole numbers, with its decimals.
pub fn average(a: i32, b: i32, c: i32) -> f64 {
    todo!()
}

/// Minutes and seconds, such as `02:05` for 125 seconds.
pub fn clock(seconds: u32) -> String {
    todo!()
}
