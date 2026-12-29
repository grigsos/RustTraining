//! Exercise 03: `ok_or` and `map_err`.
//!
//! Goal: `?` only works when the error type fits what your function returns.
//! Here that type is `String`, so convert first:
//!
//! - `option.ok_or(error)` turns `Some(v)` into `Ok(v)` and `None` into `Err(error)`.
//! - `result.map_err(|e| new_error)` keeps `Ok` and replaces the error.
//!   (`|e| ...` is a closure, Rust's `lambda e: ...`; use `|_|` to ignore `e`.)
//!
//! Python equivalent:
//!
//! ```text
//! def minutes_since_midnight(text):
//!     hour_text, colon, minute_text = text.partition(":")
//!     if not colon:
//!         raise ValueError("missing ':'")
//!     try:
//!         hour = int(hour_text)
//!     except ValueError:
//!         raise ValueError(f"bad hour: {hour_text}")
//!     try:
//!         minute = int(minute_text)
//!     except ValueError:
//!         raise ValueError(f"bad minute: {minute_text}")
//!     if hour > 23 or minute > 59:
//!         raise ValueError("out of range")
//!     return hour * 60 + minute
//! ```
//!
//! Hint: `text.split_once(':')` returns `Option<(&str, &str)>`.
//!
//! Run: `cargo test --offline -p error-handling --test ex03`

/// "09:30" gives `Ok(570)`. The error texts are exactly
/// "missing ':'", "bad hour: xx", "bad minute: yy" and "out of range".
pub fn minutes_since_midnight(text: &str) -> Result<u32, String> {
    todo!()
}

/// Minutes from `start` to `end`. Pass on any error from either time.
/// If `end` is earlier than `start`, the error is "ends before it starts".
pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    todo!()
}
