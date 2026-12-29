//! Solution 03: private fields and constructors.

pub mod bank {
    pub struct Account {
        // Private fields: code outside `bank` cannot read or write them, and
        // cannot build an `Account { .. }` itself. It has to call `open`, so
        // an account without an owner cannot exist.
        owner: String,
        balance_cents: u32,
    }

    impl Account {
        /// The constructor. An empty owner name gives `None`.
        pub fn open(owner: &str) -> Option<Self> {
            if owner.is_empty() {
                return None;
            }
            Some(Self {
                owner: owner.to_string(),
                balance_cents: 0,
            })
        }

        // Read-only access: a method that hands out a borrow or a copy.
        pub fn owner(&self) -> &str {
            &self.owner
        }

        // A method may have the same name as a field: `()` tells them apart.
        pub fn balance_cents(&self) -> u32 {
            self.balance_cents
        }

        pub fn deposit(&mut self, cents: u32) {
            self.balance_cents += cents;
        }

        /// The only way down, so the check cannot be skipped.
        pub fn withdraw(&mut self, cents: u32) -> bool {
            if cents > self.balance_cents {
                return false;
            }
            self.balance_cents -= cents;
            true
        }
    }
}
