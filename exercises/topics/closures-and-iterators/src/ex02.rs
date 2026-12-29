//! Exercise 02: `map`, `filter`, `collect`, and `iter` vs `into_iter`.
//!
//! Goal: write list comprehensions as iterator chains. `.iter()` lends you
//! each item and leaves the list alone. `.into_iter()` moves each item out and
//! uses the list up.
//!
//! Python equivalent:
//!
//! ```text
//! def even_squares(numbers):
//!     return [n * n for n in numbers if n % 2 == 0]
//!
//! def shout(words):
//!     return [w.upper() + "!" for w in words]
//!
//! def keep_long(words, min_len):
//!     return [w for w in words if len(w) >= min_len]
//! ```
//!
//! Run: `cargo test --offline -p closures-and-iterators --test ex02`

/// The squares of the even numbers, in their original order.
pub fn even_squares(numbers: &[i32]) -> Vec<i32> {
    todo!()
}

/// Every word in upper case with "!" added. The caller keeps `words`.
pub fn shout(words: &[String]) -> Vec<String> {
    todo!()
}

/// The words that are at least `min_len` bytes long.
///
/// This function owns `words`, so move the strings into the result: no
/// `clone` needed.
pub fn keep_long(words: Vec<String>, min_len: usize) -> Vec<String> {
    todo!()
}
