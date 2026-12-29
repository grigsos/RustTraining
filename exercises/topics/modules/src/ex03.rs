//! Exercise 03: private fields and constructors.
//!
//! Goal: make an account whose balance can only change through its methods.
//! `Account` has no fields yet. Add them inside the braces, WITHOUT `pub`:
//! an owner (`String`) and a balance in cents (`u32`).
//!
//! `Self` means "the type of this `impl` block", here `Account`. Build one with
//! `Self { field: value, ... }`.
//!
//! Python equivalent (nothing stops `acc._balance = -5`):
//!
//! ```text
//! class Account:
//!     @staticmethod
//!     def open(owner):
//!         if owner == "": return None
//!         return Account(owner, balance=0)
//!
//!     def deposit(self, cents): self._balance += cents
//!
//!     def withdraw(self, cents):
//!         if cents > self._balance: return False
//!         self._balance -= cents
//!         return True
//! ```
//!
//! Run: `cargo test --offline -p modules --test ex03`

pub mod bank {
    pub struct Account {}

    impl Account {
        /// The constructor. An empty owner name gives `None`.
        /// A new account has a balance of 0.
        pub fn open(owner: &str) -> Option<Self> {
            todo!()
        }

        pub fn owner(&self) -> &str {
            todo!()
        }

        pub fn balance_cents(&self) -> u32 {
            todo!()
        }

        pub fn deposit(&mut self, cents: u32) {
            todo!()
        }

        /// Takes the money and returns `true`. If there is not enough,
        /// changes nothing and returns `false`.
        pub fn withdraw(&mut self, cents: u32) -> bool {
            todo!()
        }
    }
}
