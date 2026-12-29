//! Exercise 05: trait objects with `Box<dyn Trait>`.
//!
//! Goal: keep *different* types in one list. A `Vec` holds one type only, so
//! we store `Box<dyn Discount>`: "a boxed value of some type that implements
//! `Discount`". `Box::new(value)` puts a value in a box.
//!
//! Python equivalent (3.10+):
//!
//! ```text
//! class Flat:
//!     def __init__(self, cents): self.cents = cents
//!     def apply(self, price): return max(price - self.cents, 0)
//!
//! class Percent:
//!     def __init__(self, percent): self.percent = percent
//!     def apply(self, price): return price - price * self.percent // 100
//!
//! def checkout(price, discounts):
//!     for discount in discounts:
//!         price = discount.apply(price)
//!     return price
//!
//! def from_code(code):
//!     match code:
//!         case "WELCOME": return Flat(500)
//!         case "SALE": return Percent(20)
//!         case _: return None
//! ```
//!
//! Run: `cargo test --offline -p traits-and-generics --test ex05`

/// Something that lowers a price. All prices are in cents.
pub trait Discount {
    fn apply(&self, price: u32) -> u32;
}

/// A fixed number of cents off.
pub struct Flat(pub u32);

/// A percentage off, from 0 to 100.
pub struct Percent(pub u32);

impl Discount for Flat {
    /// Never goes below 0.
    fn apply(&self, price: u32) -> u32 {
        todo!()
    }
}

impl Discount for Percent {
    /// Takes off `price * percent / 100`.
    fn apply(&self, price: u32) -> u32 {
        todo!()
    }
}

/// Apply every discount in order, each one to the result of the one before.
pub fn checkout(price: u32, discounts: &[Box<dyn Discount>]) -> u32 {
    todo!()
}

/// "WELCOME" is 500 cents off, "SALE" is 20 percent off, others are `None`.
pub fn from_code(code: &str) -> Option<Box<dyn Discount>> {
    todo!()
}
