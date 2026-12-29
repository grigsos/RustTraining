//! Exercise 05: `HashMap`, Rust's `dict`.
//!
//! Goal: keep a shop's stock. `map.entry(key).or_insert(0)` gives a place you
//! can change, adding the key first if it is missing.
//!
//! Python equivalent:
//!
//! ```text
//! def add_stock(stock, item, amount):
//!     stock[item] = stock.get(item, 0) + amount
//!
//! def quantity(stock, item):
//!     return stock.get(item, 0)
//!
//! def low_stock(stock, limit):
//!     names = []
//!     for item, amount in stock.items():
//!         if amount < limit:
//!             names.append(item)
//!     names.sort()
//!     return names
//!
//! def group_by_length(words):
//!     groups = {}
//!     for word in words:
//!         groups.setdefault(len(word), []).append(word)
//!     return groups
//! ```
//!
//! Run: `cargo test --offline -p collections --test ex05`

use std::collections::HashMap;

/// Add `amount` of `item`, creating the item if it is new.
/// (`item.to_string()` turns a `&str` into an owned `String` key.)
pub fn add_stock(stock: &mut HashMap<String, u32>, item: &str, amount: u32) {
    todo!()
}

/// How many of `item` there are. A missing item means 0.
/// (`map.get(item).copied().unwrap_or(0)` reads "the value, or else 0".)
pub fn quantity(stock: &HashMap<String, u32>, item: &str) -> u32 {
    todo!()
}

/// The names of items with fewer than `limit`, in alphabetical order.
pub fn low_stock(stock: &HashMap<String, u32>, limit: u32) -> Vec<String> {
    todo!()
}

/// Words grouped by their length, keeping their order within a group.
/// `len()` counts bytes, which is the same as letters for plain English text.
pub fn group_by_length(words: &[&str]) -> HashMap<usize, Vec<String>> {
    todo!()
}
