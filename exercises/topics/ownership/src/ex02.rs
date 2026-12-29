//! Exercise 02: shared borrows with `&`.
//!
//! Goal: let a function LOOK at data without taking it, so the caller can keep
//! using it afterwards.
//!
//! Python equivalent (Python always passes like this):
//!
//! ```text
//! def total_chars(words):
//!     return sum(len(w) for w in words)
//!
//! def count_longer_than(words, limit):
//!     return sum(1 for w in words if len(w) > limit)
//!
//! def report(words):
//!     return f"{len(words)} words, {total_chars(words)} chars"
//! ```
//!
//! `&[String]` means "a borrowed view of a list of Strings"; pass `&my_vec`.
//!
//! If these functions took `Vec<String>` (no `&`), `report` would not compile
//! when it used `words` after handing it over (E0382). The `&` is the fix.
//!
//! Run: `cargo test --offline -p ownership --test ex02`

/// Total number of bytes in all the words (`len` of each, added up).
pub fn total_chars(words: &[String]) -> usize {
    todo!()
}

/// How many words are longer than `limit`?
pub fn count_longer_than(words: &[String], limit: usize) -> usize {
    todo!()
}

/// Takes ownership of the words. Returns the text `"<n> words, <total> chars"`
/// together with the words themselves, so the caller gets them back.
/// Call `total_chars` without giving `words` away.
pub fn report(words: Vec<String>) -> (String, Vec<String>) {
    todo!()
}
