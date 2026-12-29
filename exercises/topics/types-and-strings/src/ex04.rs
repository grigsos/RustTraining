//! Exercise 04: chars and bytes.
//!
//! Goal: Rust strings are UTF-8 bytes, so "length" and "the first letter" need
//! care. `s[0]` does not compile.
//!
//! Python equivalent:
//!     len(s.encode())              # bytes
//!     len(s)                       # characters
//!     first[0] + last[0]
//!     s[:limit]
//!
//! Run: cargo test --offline -p types-and-strings --test ex04

/// How many more bytes than characters `s` has. Plain ASCII gives 0.
pub fn extra_bytes(s: &str) -> usize {
    todo!()
}

/// The first character of each name: "Ada", "Lovelace" gives "AL".
/// Use '?' for an empty name.
pub fn initials(first: &str, last: &str) -> String {
    todo!()
}

/// The first `limit` characters of `s`, or all of `s` if it is shorter.
pub fn shorten(s: &str, limit: usize) -> String {
    todo!()
}
