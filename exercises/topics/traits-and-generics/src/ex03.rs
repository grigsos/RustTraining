//! Exercise 03: `Display` and `derive`.
//!
//! Goal: teach your own type to print itself, and use the behaviour that
//! `#[derive(...)]` writes for you:
//!
//! - `Debug` allows `{:?}` (like `__repr__`)
//! - `Clone` adds `.clone()`
//! - `PartialEq` adds `==`
//! - `PartialOrd` adds `<` and `>`, comparing fields from top to bottom
//!
//! `Display` (like `__str__`) is never derived: you write it yourself.
//!
//! Python equivalent:
//!
//! ```text
//! @dataclass(order=True)
//! class Version:
//!     major: int
//!     minor: int
//!
//!     def __str__(self):
//!         return f"v{self.major}.{self.minor}"
//!
//! def newest(a, b):
//!     return copy(a if a > b else b)
//!
//! def upgrade_message(old, new):
//!     if old == new:
//!         return f"{old} is up to date"
//!     return f"{old} -> {new}"
//! ```
//!
//! Run: `cargo test --offline -p traits-and-generics --test ex03`

use std::fmt;

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
}

impl fmt::Display for Version {
    /// "v<major>.<minor>", for example "v1.4".
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// An owned copy of the newer of the two versions.
pub fn newest(a: &Version, b: &Version) -> Version {
    todo!()
}

/// "<old> is up to date" when both are equal, otherwise "<old> -> <new>".
pub fn upgrade_message(old: &Version, new: &Version) -> String {
    todo!()
}
