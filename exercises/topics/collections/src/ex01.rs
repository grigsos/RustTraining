//! Exercise 01: tuples.
//!
//! Goal: build tuples, take them apart, and return several values at once.
//! Read a field with `point.0` (not `point[0]`), or unpack with
//! `let (x, y) = point;`.
//!
//! Python equivalent:
//!
//! ```text
//! def split_seconds(total):
//!     return (total // 3600, total % 3600 // 60, total % 60)
//!
//! def midpoint(a, b):
//!     return ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
//!
//! def describe(person):
//!     name, age = person
//!     return f"{name} is {age}"
//! ```
//!
//! Run: `cargo test --offline -p collections --test ex01`

/// `(hours, minutes, seconds)` for a number of seconds.
pub fn split_seconds(total: u32) -> (u32, u32, u32) {
    todo!()
}

/// The point halfway between two `(x, y)` points.
pub fn midpoint(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    todo!()
}

/// For `("Ada", 36)` gives `"Ada is 36"`.
pub fn describe(person: (&str, u32)) -> String {
    todo!()
}
