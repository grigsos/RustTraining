//! Exercise 04: `Vec`, Rust's `list`.
//!
//! Goal: create, grow and sort vectors. Make one with `Vec::new()` or
//! `vec![1, 2, 3]`, add with `push`, and remember `mut` if it changes.
//! A `&[i32]` parameter accepts a borrowed `Vec` too: pass `&my_vec`.
//!
//! Python equivalent:
//!
//! ```text
//! def squares(n):
//!     result = []
//!     for i in range(1, n + 1):
//!         result.append(i * i)
//!     return result
//!
//! def sorted_copy(values):
//!     return sorted(values)
//!
//! def unique(values):
//!     seen = []
//!     for v in values:
//!         if v not in seen:
//!             seen.append(v)
//!     return seen
//!
//! def add_all(target, extra):
//!     for v in extra:
//!         target.append(v)
//! ```
//!
//! Run: `cargo test --offline -p collections --test ex04`

/// The squares of 1 to `n`.
pub fn squares(n: u32) -> Vec<u32> {
    todo!()
}

/// A new, sorted vector. The input stays as it is.
/// (`values.to_vec()` copies a slice into a `Vec`.)
pub fn sorted_copy(values: &[i32]) -> Vec<i32> {
    todo!()
}

/// Each value once, in the order it first appears.
pub fn unique(values: &[i32]) -> Vec<i32> {
    todo!()
}

/// Append every value of `extra` to the end of `target`.
pub fn add_all(target: &mut Vec<i32>, extra: &[i32]) {
    todo!()
}
