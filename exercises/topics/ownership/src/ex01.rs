//! Exercise 01: moves and `clone`.
//!
//! Goal: pass values into functions and get them back, and make a real copy
//! when you need two of something.
//!
//! Python equivalent:
//!
//! ```text
//! def add_item(items, item):
//!     items.append(item)
//!     return items
//!
//! def with_extra(items, extra):
//!     bigger = list(items)        # a real copy
//!     bigger.append(extra)
//!     return items, bigger
//! ```
//!
//! Also fix this in your head (or in `fix_me` below). It does NOT compile (E0382):
//!
//! ```text
//! pub fn fix_me(name: String) -> (String, String) {
//!     let first = name;           // `name` moves into `first`
//!     let second = name;          // error: use of moved value
//!     (first, second)
//! }
//! ```
//!
//! Run: `cargo test --offline -p ownership --test ex01`

/// Takes ownership of the list, adds `item` at the end and gives the list back.
pub fn add_item(items: Vec<String>, item: String) -> Vec<String> {
    todo!()
}

/// Returns `(original, bigger)`: `bigger` is a copy of `items` with `extra` added.
/// The original must stay unchanged.
pub fn with_extra(items: Vec<String>, extra: String) -> (Vec<String>, Vec<String>) {
    todo!()
}

/// The fixed version of the broken code above: return the name twice.
pub fn fix_me(name: String) -> (String, String) {
    todo!()
}
