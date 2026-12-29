//! Exercise 03: `Option` instead of sentinel values.
//!
//! Goal: stop returning -1 and "" to mean "nothing". Return `Option`, so the
//! compiler makes every caller think about the missing case.
//!
//! Python equivalent:
//!
//! ```text
//! def price_of(menu, name):
//!     return next((p for n, p in menu if n == name), None)
//!
//! def average_price(menu):
//!     return sum(p for _, p in menu) // len(menu) if menu else None
//!
//! def receipt_line(menu, name):
//!     price = price_of(menu, name)
//!     return f"{name}: not sold" if price is None else f"{name}: {price}"
//! ```
//!
//! The clumsy Rust. It compiles and mostly works, but please do not copy it:
//!
//! ```text
//! pub fn price_of(menu: &[(&str, u32)], name: String) -> i64 {
//!     for i in 0..menu.len() {
//!         if menu[i].0 == name {
//!             return menu[i].1 as i64;
//!         }
//!     }
//!     return -1; // every caller must remember this
//! }
//!
//! pub fn average_price(menu: &[(&str, u32)]) -> i64 {
//!     let mut sum = 0;
//!     for i in 0..menu.len() {
//!         sum += menu[i].1;
//!     }
//!     return (sum / menu.len() as u32) as i64; // panics on an empty menu
//! }
//!
//! pub fn receipt_line(menu: &[(&str, u32)], name: String) -> String {
//!     let price = price_of(menu, name.clone());
//!     if price != -1 {
//!         return format!("{}: {}", name, price);
//!     } else {
//!         return format!("{}: not sold", name);
//!     }
//! }
//! ```
//!
//! Run: `cargo test --offline -p idioms --test ex03`

/// Price of the first menu entry called `name`, if there is one.
/// A menu is a slice of (name, price) pairs.
pub fn price_of(menu: &[(&str, u32)], name: &str) -> Option<u32> {
    todo!()
}

/// Average price, rounded down. `None` for an empty menu.
pub fn average_price(menu: &[(&str, u32)]) -> Option<u32> {
    todo!()
}

/// "tea: 3" for something on the menu, "cake: not sold" otherwise.
pub fn receipt_line(menu: &[(&str, u32)], name: &str) -> String {
    todo!()
}
