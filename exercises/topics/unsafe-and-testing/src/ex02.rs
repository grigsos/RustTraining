//! Exercise 02: panics and `#[should_panic]`.
//!
//! Goal: a `panic!` means "the caller has a bug", a bit like a failing
//! `assert` in Python. Make these functions panic with a clear message, and
//! offer a second version that returns `None` instead. Look at
//! `tests/ex02.rs` to see how a test expects a panic.
//!
//! Python equivalent:
//!
//! ```text
//! def percent(part, whole):
//!     assert whole != 0, "whole must not be zero"
//!     assert part <= whole, "part must not exceed whole"
//!     return part * 100 // whole
//!
//! def checked_percent(part, whole):
//!     if whole == 0 or part > whole:
//!         return None
//!     return percent(part, whole)
//!
//! # pytest:
//! with pytest.raises(AssertionError, match="whole must not be zero"):
//!     percent(1, 0)
//! ```
//!
//! Run: `cargo test --offline -p unsafe-and-testing --test ex02`

/// `part` as a whole percentage of `whole`, rounded down.
///
/// Panics with "whole must not be zero" or "part must not exceed whole".
pub fn percent(part: u32, whole: u32) -> u32 {
    todo!()
}

/// Like `percent`, but `None` instead of a panic.
pub fn checked_percent(part: u32, whole: u32) -> Option<u32> {
    todo!()
}
