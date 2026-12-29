//! Exercise 04: re-exports with `pub use`.
//!
//! Goal: a tiny shop split into two private modules. Outsiders do not see the
//! modules, only `Product` and `Cart`, which the `pub use` lines at the bottom
//! lift up. You add the private fields, and one method that only this crate
//! can call:
//!
//! - `Product` holds a name and a price in cents.
//! - Give `Product` a `pub(crate) fn price_cents(&self) -> u32`, so that `Cart`
//!   can read the price but users of your library cannot.
//! - `Cart` holds a size limit and whatever it needs to remember its products.
//!
//! Python equivalent (`shop/__init__.py`):
//!
//! ```text
//! from ._catalog import Product
//! from ._checkout import Cart
//! __all__ = ["Product", "Cart"]
//! ```
//!
//! Run: `cargo test --offline -p modules --test ex04`

mod catalog {
    pub struct Product {}

    impl Product {
        pub fn new(name: &str, price_cents: u32) -> Self {
            todo!()
        }

        pub fn name(&self) -> &str {
            todo!()
        }
    }
}

mod checkout {
    // `crate` is the root of this library, `ex04` is this file.
    // Add a `use` line for `Product` if you want to write the short name.

    pub struct Cart {}

    impl Cart {
        /// An empty cart that holds at most `max_items` products.
        pub fn with_limit(max_items: usize) -> Self {
            todo!()
        }

        /// Adds the product and returns `true`, or returns `false` if the cart
        /// is full. The same product may be added more than once.
        pub fn add(&mut self, product: &super::catalog::Product) -> bool {
            todo!()
        }

        pub fn total_cents(&self) -> u32 {
            todo!()
        }

        /// The product names in the order added, joined with ", ".
        pub fn summary(&self) -> String {
            todo!()
        }
    }
}

pub use catalog::Product;
pub use checkout::Cart;
