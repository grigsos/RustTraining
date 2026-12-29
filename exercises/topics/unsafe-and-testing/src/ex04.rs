//! Exercise 04: write your own tests.
//!
//! Goal: implement `normalize_username`, and test it yourself in the `tests`
//! module at the bottom of THIS file. Try writing each test before the code
//! that makes it pass.
//!
//! Python equivalent:
//!
//! ```text
//! def normalize_username(raw):
//!     name = raw.strip().lower()
//!     if not name:
//!         raise ValueError("empty")
//!     if len(name) > 12:
//!         raise ValueError("too long")
//!     for c in name:
//!         if not (c.isascii() and (c.isalnum() or c == "_")):
//!             raise ValueError(f"bad character: {c}")
//!     return name
//! ```
//!
//! Run your tests: `cargo test --offline -p unsafe-and-testing --lib ex04`
//! Then check:     `cargo test --offline -p unsafe-and-testing --test ex04`

/// Why a username is rejected.
#[derive(Debug, PartialEq)]
pub enum UsernameError {
    Empty,
    TooLong,
    BadCharacter(char),
}

/// Trims surrounding spaces and lowercases. Then, checked in this order:
/// nothing left is `Empty`; more than 12 characters is `TooLong`; anything
/// but ASCII letters, digits and `_` is `BadCharacter` (the first one found).
pub fn normalize_username(raw: &str) -> Result<String, UsernameError> {
    todo!()
}

// Compiled only for `cargo test`; your normal program never contains it.
#[cfg(test)]
mod tests {
    // Brings `normalize_username` and `UsernameError` into this module.
    use super::*;

    #[test]
    fn lowercases_and_trims() {
        assert_eq!(normalize_username("  Ada "), Ok("ada".to_string()));
    }

    // Add at least three tests of your own below. Ideas: empty input, only
    // spaces, exactly 12 and 13 characters, a space in the middle.
}
