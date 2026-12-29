//! Solution 04: re-exports with `pub use`.

mod catalog {
    pub struct Product {
        name: String,
        price_cents: u32,
    }

    impl Product {
        pub fn new(name: &str, price_cents: u32) -> Self {
            Self {
                name: name.to_string(),
                price_cents,
            }
        }

        pub fn name(&self) -> &str {
            &self.name
        }

        // Visible to `checkout` next door, invisible to other crates.
        pub(crate) fn price_cents(&self) -> u32 {
            self.price_cents
        }
    }
}

mod checkout {
    // `super::catalog::Product` would work too. A `crate::` path starts at the
    // root, a `super::` path starts at the parent.
    use super::catalog::Product;

    pub struct Cart {
        max_items: usize,
        names: Vec<String>,
        total_cents: u32,
    }

    impl Cart {
        pub fn with_limit(max_items: usize) -> Self {
            Self {
                max_items,
                names: Vec::new(),
                total_cents: 0,
            }
        }

        pub fn add(&mut self, product: &Product) -> bool {
            if self.names.len() == self.max_items {
                return false;
            }
            // We only borrow the product, so keep our own copy of the name.
            self.names.push(product.name().to_string());
            self.total_cents += product.price_cents();
            true
        }

        pub fn total_cents(&self) -> u32 {
            self.total_cents
        }

        pub fn summary(&self) -> String {
            self.names.join(", ")
        }
    }
}

// The modules stay private, these two names become part of the public API.
// Users write `ex04::Cart` and never learn that `checkout` exists, so you can
// reorganise the modules later without breaking their code.
pub use catalog::Product;
pub use checkout::Cart;
