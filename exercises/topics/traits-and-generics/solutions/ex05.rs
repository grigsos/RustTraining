//! Solution 05: trait objects with `Box<dyn Trait>`.

/// Something that lowers a price. All prices are in cents.
pub trait Discount {
    fn apply(&self, price: u32) -> u32;
}

/// A fixed number of cents off.
pub struct Flat(pub u32);

/// A percentage off, from 0 to 100.
pub struct Percent(pub u32);

impl Discount for Flat {
    fn apply(&self, price: u32) -> u32 {
        // A `u32` cannot be negative. `saturating_sub` stops at 0.
        price.saturating_sub(self.0)
    }
}

impl Discount for Percent {
    fn apply(&self, price: u32) -> u32 {
        price - price * self.0 / 100
    }
}

/// Apply every discount in order.
pub fn checkout(price: u32, discounts: &[Box<dyn Discount>]) -> u32 {
    let mut total = price;
    for discount in discounts {
        // Which `apply` runs is decided while the program runs.
        total = discount.apply(total);
    }
    total
}

/// The discount that belongs to a voucher code.
pub fn from_code(code: &str) -> Option<Box<dyn Discount>> {
    // The arms build different types. The return type tells Rust to treat
    // both boxes as `Box<dyn Discount>`. `impl Discount` could not do this.
    match code {
        "WELCOME" => Some(Box::new(Flat(500))),
        "SALE" => Some(Box::new(Percent(20))),
        _ => None,
    }
}
