//! Exercise 05: a safe wrapper around `unsafe`.
//!
//! Goal: use a tiny `unsafe` block inside an ordinary safe function. The
//! function checks first, so no caller can misuse it. Write a `// SAFETY:`
//! comment above each block saying why it is fine.
//!
//! This is for practice: in real code `values.first()`, `values.last()` and
//! `values.get(i)` already do the job without `unsafe`.
//!
//! Python equivalent (Python checks every index for you):
//!
//! ```text
//! def first_and_last(values):
//!     if not values:
//!         return None
//!     return values[0], values[-1]
//!
//! def get_or(values, index, fallback):
//!     return values[index] if index < len(values) else fallback
//! ```
//!
//! Run: `cargo test --offline -p unsafe-and-testing --test ex05`

/// The first and last element, or `None` for an empty slice.
///
/// Use `unsafe { *values.get_unchecked(i) }`, which skips the bounds check.
pub fn first_and_last(values: &[i32]) -> Option<(i32, i32)> {
    todo!()
}

/// The element at `index`, or `fallback` if there is none.
///
/// Use a raw pointer: `values.as_ptr()` points at the first element,
/// `.add(index)` moves along, and `*` reads (only allowed inside `unsafe`).
pub fn get_or(values: &[i32], index: usize, fallback: i32) -> i32 {
    todo!()
}
