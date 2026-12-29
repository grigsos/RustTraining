//! Exercise 05: the coffee shop receipt.
//!
//! Goal: combine everything. Money is counted in whole cents (250 means
//! 2.50 EUR), so no rounding surprises. Each function can use the ones above it.
//!
//! Python equivalent:
//!
//! ```text
//! def euros(cents: int) -> str:
//!     return f"{cents // 100}.{cents % 100:02}"
//!
//! def discount(subtotal: int) -> int:
//!     return subtotal // 10 if subtotal >= 2000 else 0
//!
//! def total(quantity: int, unit_cents: int, is_member: bool) -> int:
//!     amount = quantity * unit_cents
//!     amount -= discount(amount)
//!     if is_member and amount >= 100:
//!         amount -= 100
//!     return amount
//!
//! def receipt(quantity: int, unit_cents: int, is_member: bool) -> str:
//!     due = total(quantity, unit_cents, is_member)
//!     return f"{quantity} x {euros(unit_cents)} = {euros(due)} EUR"
//! ```
//!
//! Run: `cargo test --offline -p basics --test ex05`

/// Cents written as euros: 1205 becomes `12.05`.
pub fn euros(cents: u32) -> String {
    todo!()
}

/// 10% off (rounded down) from 20.00 EUR upwards, otherwise nothing.
pub fn discount(subtotal: u32) -> u32 {
    todo!()
}

/// Price after the discount. Members then get 1.00 EUR off, if at least
/// 1.00 EUR is left to pay.
pub fn total(quantity: u32, unit_cents: u32, is_member: bool) -> u32 {
    todo!()
}

/// A line such as `2 x 2.50 = 5.00 EUR`.
pub fn receipt(quantity: u32, unit_cents: u32, is_member: bool) -> String {
    todo!()
}
