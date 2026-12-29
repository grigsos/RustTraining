//! Exercise 04: your own error enum.
//!
//! Goal: a `String` error is only good for printing. An `enum` lets the caller
//! `match` on WHAT went wrong and use the data attached to it.
//!
//! Python equivalent:
//!
//! ```text
//! class BadAmount(Exception): ...       # carries the text
//! class UnknownItem(Exception): ...     # carries the name
//! class NotEnoughMoney(Exception): ...  # carries how much is missing
//!
//! PRICES = {"cola": 150, "crisps": 100, "chocolate": 120}
//!
//! def buy(item, paid_text):
//!     if item not in PRICES:
//!         raise UnknownItem(item)
//!     try:
//!         paid = int(paid_text)
//!     except ValueError:
//!         raise BadAmount(paid_text)
//!     if paid < PRICES[item]:
//!         raise NotEnoughMoney(PRICES[item] - paid)
//!     return paid - PRICES[item]
//! ```
//!
//! Run: `cargo test --offline -p error-handling --test ex04`

/// Everything that can go wrong at the vending machine.
/// The `derive` line lets tests print (`Debug`) and compare (`PartialEq`) it.
#[derive(Debug, PartialEq)]
pub enum VendError {
    UnknownItem(String),
    BadAmount(String),
    NotEnoughMoney { missing: u32 },
}

/// The price in cents: cola 150, crisps 100, chocolate 120.
pub fn price_of(item: &str) -> Option<u32> {
    todo!()
}

/// Return the change. Check the item first, then the amount, then the money.
/// Use `ok_or`, `map_err` and `?`.
pub fn buy(item: &str, paid_text: &str) -> Result<u32, VendError> {
    todo!()
}

/// A message for the customer:
/// "we do not sell tea", "'abc' is not an amount", "insert 30 more cents".
pub fn explain(error: &VendError) -> String {
    todo!()
}
