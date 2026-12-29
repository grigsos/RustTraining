//! Exercise 05: break up one giant function.
//!
//! Goal: turn a function that parses, totals, searches and formats into three
//! small ones. Use a struct with named fields instead of parallel lists.
//!
//! Python equivalent of what you are building:
//!
//! ```text
//! def parse_sale(line):
//!     parts = line.split()
//!     if len(parts) == 2 and parts[1].isdecimal():
//!         return Sale(parts[0], int(parts[1]))
//!     return None
//!
//! def totals(log):
//!     result = collections.Counter()
//!     for sale in filter(None, map(parse_sale, log.splitlines())):
//!         result[sale.item] += sale.quantity
//!     return result
//!
//! def report(log):
//!     ranked = sorted(totals(log).items(), key=lambda kv: (-kv[1], kv[0]))
//!     if not ranked:
//!         return "no sales"
//!     item, quantity = ranked[0]
//!     return f"best: {item} ({quantity})"
//! ```
//!
//! The clumsy Rust. It compiles and works only on a tidy, non-empty log:
//!
//! ```text
//! pub fn report(log: String) -> String {
//!     let lines: Vec<&str> = log.lines().collect();
//!     let mut names: Vec<String> = Vec::new();
//!     let mut counts: Vec<u32> = Vec::new();
//!     for i in 0..lines.len() {
//!         let parts: Vec<&str> = lines[i].split(' ').collect();
//!         let name = parts[0].to_string();
//!         let count: u32 = parts[1].parse().unwrap();
//!         let mut found = -1;
//!         for j in 0..names.len() {
//!             if names[j] == name {
//!                 found = j as i32;
//!             }
//!         }
//!         if found == -1 {
//!             names.push(name.clone());
//!             counts.push(count);
//!         } else {
//!             counts[found as usize] += count;
//!         }
//!     }
//!     let mut best = 0;
//!     for i in 1..names.len() {
//!         if counts[i] > counts[best] || (counts[i] == counts[best] && names[i] < names[best]) {
//!             best = i;
//!         }
//!     }
//!     return format!("best: {} ({})", names[best], counts[best]); // panics if empty
//! }
//! ```
//!
//! Run: `cargo test --offline -p idioms --test ex05`

use std::collections::BTreeMap;

/// One line of the log. `item` borrows from the text it was read from
/// (the `'a` says the struct cannot outlive that text).
#[derive(Debug, PartialEq)]
pub struct Sale<'a> {
    pub item: &'a str,
    pub quantity: u32,
}

/// Read a line made of exactly two words, an item and a whole number.
/// Anything else gives `None`.
pub fn parse_sale(line: &str) -> Option<Sale<'_>> {
    todo!()
}

/// Total quantity per item. Lines that are not sales are ignored.
/// (A `BTreeMap` is a dict that keeps its keys sorted.)
pub fn totals(log: &str) -> BTreeMap<&str, u32> {
    todo!()
}

/// "best: ITEM (TOTAL)" for the highest total, or "no sales".
/// On a tie, the item that comes first alphabetically wins.
pub fn report(log: &str) -> String {
    todo!()
}
