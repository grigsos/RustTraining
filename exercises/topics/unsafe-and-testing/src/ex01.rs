//! Exercise 01: make code testable.
//!
//! Goal: a function that calls `input()` and `print()` is hard to test. Keep
//! the thinking in functions that take arguments and return values, and report
//! bad input with `Result` so that a test can check it.
//!
//! Python equivalent:
//!
//! ```text
//! # Hard to test:
//! def main():
//!     total, people = int(input()), int(input())
//!     print(total / people)
//!
//! # Easy to test:
//! def split_bill(total_cents, people):
//!     if people == 0:
//!         raise ValueError("no people")
//!     share, rest = divmod(total_cents, people)
//!     return [share + 1] * rest + [share] * (people - rest)
//!
//! def format_cents(cents):
//!     return f"{cents // 100}.{cents % 100:02}"
//! ```
//!
//! Run: `cargo test --offline -p unsafe-and-testing --test ex01`

/// Why a bill cannot be split.
/// (`derive` gives the type what `assert_eq!` needs: comparing and printing.)
#[derive(Debug, PartialEq)]
pub enum BillError {
    NoPeople,
}

/// Splits `total_cents` over `people`. The shares add up to the total and
/// differ by at most 1 cent; the larger shares come first.
/// Zero people is `Err(BillError::NoPeople)`.
pub fn split_bill(total_cents: u64, people: usize) -> Result<Vec<u64>, BillError> {
    todo!()
}

/// 1234 becomes "12.34" and 5 becomes "0.05".
pub fn format_cents(cents: u64) -> String {
    todo!()
}
