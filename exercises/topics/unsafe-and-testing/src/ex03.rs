//! Exercise 03: edge cases and table-driven tests.
//!
//! Goal: get the boundaries right. The test file lists many inputs and the
//! expected answers in one table and loops over it, which is the plain Rust
//! stand-in for `@pytest.mark.parametrize`.
//!
//! Python equivalent:
//!
//! ```text
//! def shipping_cost(grams):
//!     if grams == 0 or grams > 20_000:
//!         return None
//!     if grams <= 500:
//!         return 4
//!     if grams <= 2_000:
//!         return 7
//!     return 15
//!
//! def slugify(title):
//!     words = "".join(c if c.isascii() and c.isalnum() else " " for c in title)
//!     return "-".join(words.lower().split())
//! ```
//!
//! Run: `cargo test --offline -p unsafe-and-testing --test ex03`

/// Price by weight: up to 500 g costs 4, up to 2000 g costs 7, up to
/// 20000 g costs 15. A weight of 0 or above 20000 cannot be sent (`None`).
pub fn shipping_cost(grams: u32) -> Option<u32> {
    todo!()
}

/// Lowercase words joined by single `-`. Only ASCII letters and digits are
/// kept; everything else separates words. No `-` at the start or end.
///
/// Useful: `c.is_ascii_alphanumeric()`, `c.to_ascii_lowercase()`,
/// `text.ends_with('-')`, `text.push(c)`, `text.pop()`.
pub fn slugify(title: &str) -> String {
    todo!()
}
