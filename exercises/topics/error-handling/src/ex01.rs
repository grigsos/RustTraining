//! Exercise 01: `Result` and `match`.
//!
//! Goal: report a failure by RETURNING it instead of raising it, then handle
//! both cases with `match`.
//!
//! Python equivalent:
//!
//! ```text
//! def divide(a, b):
//!     if b == 0:
//!         raise ValueError("cannot divide by zero")
//!     return a // b
//!
//! def describe(a, b):
//!     try:
//!         return f"{a} / {b} = {divide(a, b)}"
//!     except ValueError as e:
//!         return f"error: {e}"
//! ```
//!
//! Run: `cargo test --offline -p error-handling --test ex01`

/// `Ok(a / b)`, or `Err` with the text "cannot divide by zero" when `b` is 0.
pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    todo!()
}

/// Calls `divide` and gives "7 / 2 = 3" on success,
/// or "error: cannot divide by zero" on failure.
pub fn describe(a: i32, b: i32) -> String {
    todo!()
}
