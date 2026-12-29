//! Exercise 03: reducing a sequence to one answer with `sum`, `fold`, `any`
//! and `all`.
//!
//! Goal: replace accumulator loops with one iterator method each.
//!
//! Python equivalent:
//!
//! ```text
//! def total_length(words):
//!     return sum(len(w) for w in words)
//!
//! def has_negative(numbers):
//!     return any(n < 0 for n in numbers)
//!
//! def all_digits(text):
//!     return all(c in "0123456789" for c in text)
//!
//! def digits_to_number(digits):
//!     return functools.reduce(lambda acc, d: acc * 10 + d, digits, 0)
//! ```
//!
//! Run: `cargo test --offline -p closures-and-iterators --test ex03`

/// The lengths of all the words added together.
pub fn total_length(words: &[&str]) -> usize {
    todo!()
}

/// Is any number below zero?
pub fn has_negative(numbers: &[i32]) -> bool {
    todo!()
}

/// Is every character a digit from 0 to 9? (True for empty text, as in
/// Python.) `text.chars()` is an iterator over the characters.
pub fn all_digits(text: &str) -> bool {
    todo!()
}

/// Join digits into a number: `[4, 0, 7]` gives `407`. Use `fold`.
pub fn digits_to_number(digits: &[u32]) -> u32 {
    todo!()
}
