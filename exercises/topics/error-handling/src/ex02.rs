//! Exercise 02: the `?` operator.
//!
//! Goal: let errors travel up to the caller. `value?` means "if this is `Ok`,
//! unwrap it; if it is `Err`, return that error from this function now".
//!
//! Python equivalent (exceptions travel up by themselves):
//!
//! ```text
//! def add_texts(a, b):
//!     return int(a) + int(b)
//!
//! def sum_all(texts):
//!     total = 0
//!     for text in texts:
//!         total += int(text)
//!     return total
//!
//! def add_or_zero(a, b):
//!     try:
//!         return add_texts(a, b)
//!     except ValueError:
//!         return 0
//! ```
//!
//! `ParseIntError` is the error type that `str::parse` gives for integers.
//!
//! Run: `cargo test --offline -p error-handling --test ex02`

use std::num::ParseIntError;

/// Parse both texts and add them. Use `?` twice.
pub fn add_texts(a: &str, b: &str) -> Result<i32, ParseIntError> {
    todo!()
}

/// Parse and add every text. The first bad one stops the loop.
/// An empty slice gives `Ok(0)`.
pub fn sum_all(texts: &[&str]) -> Result<i32, ParseIntError> {
    todo!()
}

/// Like `add_texts`, but give 0 when either text is not a number.
/// This returns a plain `i32`, so `?` cannot be used here: `match` instead.
pub fn add_or_zero(a: &str, b: &str) -> i32 {
    todo!()
}
