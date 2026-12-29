//! Stage 02: parsing a line of text, with your own error type.
//!
//! Goal: turn `"12.50 food lunch with Sam"` into an `Expense`, and report what
//! is wrong when you cannot. The layout is: amount, category, description.
//!
//! Python equivalent:
//!
//! ```text
//! def parse_line(line):
//!     parts = line.split(maxsplit=2)
//!     if not parts:
//!         raise EmptyLine()
//!     cents = parse_amount(parts[0])            # may raise BadAmount
//!     if len(parts) < 2:
//!         raise MissingDescription()
//!     category = Category(parts[1].lower())     # may raise UnknownCategory
//!     if len(parts) < 3:
//!         raise MissingDescription()
//!     return Expense(parts[2], cents, category)
//! ```
//!
//! Run: `cargo test --offline -p capstone --test ex02`

use std::str::FromStr;
use thiserror::Error;

/// What the money was spent on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Food,
    Travel,
    Rent,
    Other,
}

/// One thing you paid for, with the amount in whole cents.
#[derive(Debug, Clone, PartialEq)]
pub struct Expense {
    pub description: String,
    pub cents: u32,
    pub category: Category,
}

/// Everything that can be wrong with a line of input.
#[derive(Debug, PartialEq, Error)]
pub enum ParseError {
    #[error("the line is empty")]
    Empty,
    #[error("bad amount: {0}")]
    BadAmount(String),
    #[error("unknown category: {0}")]
    UnknownCategory(String),
    #[error("missing description")]
    MissingDescription,
}

impl FromStr for Category {
    type Err = ParseError;

    /// Accepts `food`, `travel`, `rent` and `other` in any letter case.
    /// The error carries the word exactly as it was given.
    fn from_str(word: &str) -> Result<Self, Self::Err> {
        todo!()
    }
}

/// Turns `"12"`, `"12.5"` or `"12.50"` into cents (1200, 1250, 1250).
///
/// Only digits and at most one point are allowed, with 1 or 2 digits after the
/// point. Anything else, including a number too big for `u32` cents, is
/// `BadAmount` carrying the whole input.
pub fn parse_amount(text: &str) -> Result<u32, ParseError> {
    todo!()
}

/// Parses a whole line. Check from left to right and report the first problem.
/// The description is everything after the category, with single spaces.
pub fn parse_line(line: &str) -> Result<Expense, ParseError> {
    todo!()
}
