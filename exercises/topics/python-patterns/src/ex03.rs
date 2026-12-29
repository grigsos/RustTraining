//! Exercise 03: a dict of dicts becomes a map of typed structs.
//!
//! Goal: keep the outer dict (its keys are real data: product names) and turn
//! each inner dict into a struct (its keys are fixed: they are field names).
//! A misspelled field is then a compile error, not a `KeyError`.
//!
//! Python original:
//!
//! ```text
//! stock = {}
//!
//! def add_item(stock, name, quantity, price_cents):
//!     stock[name] = {"quantity": quantity, "price_cents": price_cents}
//!
//! def total_value(stock):
//!     return sum(i["quantity"] * i["price_cents"] for i in stock.values())
//!
//! def sell(stock, name, amount):
//!     if name not in stock:
//!         raise KeyError(f"unknown item: {name}")
//!     item = stock[name]
//!     if amount > item["quantity"]:
//!         raise ValueError(f"not enough {name}")
//!     item["quantity"] -= amount
//!     return amount * item["price_cents"]
//!
//! def sold_out(stock):
//!     return sorted(n for n, i in stock.items() if i["quantity"] == 0)
//! ```
//!
//! Run: `cargo test --offline -p python-patterns --test ex03`

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub quantity: u32,
    pub price_cents: u32,
}

/// `type` gives a long type a short name, like a Python type alias.
pub type Stock = HashMap<String, Item>;

/// Add an item, replacing any item with the same name.
pub fn add_item(stock: &mut Stock, name: &str, quantity: u32, price_cents: u32) {
    todo!()
}

/// The sum of quantity times price over all items.
pub fn total_value(stock: &Stock) -> u32 {
    todo!()
}

/// Remove `amount` from the item and return the cost in cents.
/// Errors: "unknown item: NAME" or "not enough NAME". On error nothing changes.
pub fn sell(stock: &mut Stock, name: &str, amount: u32) -> Result<u32, String> {
    todo!()
}

/// Names of items with quantity 0, in alphabetical order.
pub fn sold_out(stock: &Stock) -> Vec<String> {
    todo!()
}
