//! Exercise 04: generic functions with trait bounds.
//!
//! Goal: write each function once for many types. `<T: Display>` means
//! "any type `T`, as long as it implements `Display`". The bound is what
//! allows you to print, compare or copy a `T` inside the function.
//!
//! Python equivalent (3.12+):
//!
//! ```text
//! def largest[T](items: list[T]) -> T | None:
//!     return max(items, default=None)
//!
//! def count_of[T](items: list[T], wanted: T) -> int:
//!     return items.count(wanted)
//!
//! def bracketed[T](items: list[T]) -> str:
//!     return "".join(f"[{item}]" for item in items)
//! ```
//!
//! Run: `cargo test --offline -p traits-and-generics --test ex04`

use std::fmt::Display;

/// The largest item, or `None` for an empty slice. Use a `for` loop.
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    todo!()
}

/// How many items are equal to `wanted`.
pub fn count_of<T: PartialEq>(items: &[T], wanted: &T) -> usize {
    todo!()
}

/// Every item in square brackets, joined: [1, 2] gives "[1][2]".
pub fn bracketed<T: Display>(items: &[T]) -> String {
    todo!()
}
