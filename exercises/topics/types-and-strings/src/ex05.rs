//! Exercise 05: formatting.
//!
//! Goal: build exact strings with `format!`. The part after `:` works almost
//! like in an f-string.
//!
//! Python equivalent:
//!     f"#{number:05}"
//!     f"#{red:02x}{green:02x}{blue:02x}"
//!     f"{item:<8}|{price:>7.2f}"
//!     f"{done}/{total} ({done / total * 100:.1f}%)"
//!
//! Run: cargo test --offline -p types-and-strings --test ex05

/// 42 becomes "#00042".
pub fn ticket_code(number: u32) -> String {
    todo!()
}

/// A web colour: (255, 136, 0) becomes "#ff8800".
pub fn hex_colour(red: u8, green: u8, blue: u8) -> String {
    todo!()
}

/// The item left-aligned in 8 columns, a "|", then the price right-aligned
/// in 7 columns with 2 decimals: "tea     |   2.50".
pub fn menu_line(item: &str, price: f64) -> String {
    todo!()
}

/// Looks like "3/8 (37.5%)", with 1 decimal. `total` is never 0.
pub fn progress(done: u32, total: u32) -> String {
    todo!()
}
