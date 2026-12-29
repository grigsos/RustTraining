//! Exercise 05: `FromStr`, `parse`, and `From` for errors.
//!
//! Goal: turn text such as `"apple:3"` into an `Order`. Implement `FromStr`
//! and `"apple:3".parse::<Order>()` works. Implement `From<ParseIntError>`
//! for your error and `?` converts it for you.
//!
//! Python equivalent:
//!
//! ```text
//! def parse_order(line):
//!     item, sep, quantity = line.partition(":")
//!     if not sep:
//!         raise ValueError("missing colon")
//!     if not item:
//!         raise ValueError("empty item")
//!     return (item, int(quantity))
//!
//! def total_quantity(lines):
//!     return sum(parse_order(line)[1] for line in lines)
//! ```
//!
//! Tip: `line.split_once(':')` returns `Option<(&str, &str)>`.
//!
//! Run: `cargo test --offline -p conversions --test ex05`

use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
pub struct Order {
    pub item: String,
    pub quantity: u32,
}

#[derive(Debug, PartialEq)]
pub enum OrderError {
    MissingColon,
    EmptyItem,
    BadQuantity(ParseIntError),
}

/// Wrap a number-parsing error in `OrderError::BadQuantity`.
impl From<ParseIntError> for OrderError {
    fn from(e: ParseIntError) -> Self {
        todo!()
    }
}

/// Check in this order: the colon, then the item, then the quantity.
impl FromStr for Order {
    type Err = OrderError;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        todo!()
    }
}

/// Add up the quantities of all the lines. Stop at the first bad line and
/// return its error.
pub fn total_quantity(lines: &[&str]) -> Result<u32, OrderError> {
    todo!()
}
