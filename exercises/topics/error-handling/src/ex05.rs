//! Exercise 05: `thiserror`.
//!
//! Goal: turn an enum into a real error type with little code.
//!
//! - `#[derive(Error)]` makes it a standard Rust error.
//! - `#[error("...")]` above a variant is its message (what `str(e)` is in
//!   Python). `{0}` is the first field of the variant.
//! - `#[from]` in front of a field lets `?` convert that error into yours,
//!   so no `map_err` is needed.
//!
//! Python equivalent:
//!
//! ```text
//! class OrderError(Exception): ...
//! PRICES = {"apple": 30, "bread": 250, "milk": 120}
//!
//! def line_cost(line):                  # line looks like "apple:3"
//!     name, colon, qty_text = line.partition(":")
//!     if not colon:
//!         raise OrderError(f"no ':' in '{line}'")
//!     if name not in PRICES:
//!         raise OrderError(f"unknown item: {name}")
//!     try:
//!         qty = int(qty_text)
//!     except ValueError as e:
//!         raise OrderError(f"bad quantity: {e}") from e
//!     if qty == 0:
//!         raise OrderError("quantity is zero")
//!     return PRICES[name] * qty
//! ```
//!
//! Your jobs: write the four messages, add `#[from]`, then the two functions.
//!
//! Run: `cargo test --offline -p error-handling --test ex05`

use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum OrderError {
    // TODO: "no ':' in 'LINE'"
    #[error("todo")]
    MissingColon(String),
    // TODO: "unknown item: NAME"
    #[error("todo")]
    UnknownItem(String),
    // TODO: "bad quantity: " followed by the parse error, and add `#[from]`
    #[error("todo")]
    BadQuantity(ParseIntError),
    // TODO: "quantity is zero"
    #[error("todo")]
    ZeroQuantity,
}

/// The cost of one "name:quantity" line. Prices: apple 30, bread 250, milk 120.
/// Check in this order: colon, item, quantity is a number, quantity is not 0.
pub fn line_cost(line: &str) -> Result<u32, OrderError> {
    todo!()
}

/// The cost of all the lines, or the first error.
pub fn order_total(lines: &[&str]) -> Result<u32, OrderError> {
    todo!()
}
