//! Exercise 04: `Option<T>` and `if let`.
//!
//! Goal: say "there may be no answer" in the type. `Option<u32>` is either
//! `Some(number)` or `None`, and you cannot use the number without checking.
//!
//! Python equivalent:
//!
//! ```text
//! def price_of(item) -> int | None:
//!     match item:
//!         case "apple": return 40
//!         case "bread": return 250
//!         case "milk": return 120
//!         case _: return None
//!
//! def price_text(item):
//!     if (cents := price_of(item)) is not None:
//!         return f"{item}: {cents} cents"
//!     return f"{item}: not sold"
//!
//! def basket_total(items):
//!     total = 0
//!     for item in items:
//!         if (cents := price_of(item)) is not None:
//!             total += cents
//!     return total
//! ```
//!
//! `&[&str]` is a list of pieces of text that the function only reads.
//!
//! Run: `cargo test --offline -p enums --test ex04`

/// Price in cents: "apple" 40, "bread" 250, "milk" 120. Anything else: `None`.
pub fn price_of(item: &str) -> Option<u32> {
    todo!()
}

/// "milk: 120 cents", or "soap: not sold". Use `price_of` and `if let`.
pub fn price_text(item: &str) -> String {
    todo!()
}

/// Total price of the items. Items that are not sold add nothing.
pub fn basket_total(items: &[&str]) -> u32 {
    todo!()
}
