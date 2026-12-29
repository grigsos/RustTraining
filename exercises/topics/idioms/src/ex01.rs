//! Exercise 01: iterators instead of index loops.
//!
//! Goal: rewrite two index loops so that no index appears anywhere.
//!
//! Python equivalent:
//!
//! ```text
//! def total_passing(scores):
//!     return sum(s for s in scores if s >= 50)
//!
//! def longest_word(words):
//!     return max(words, key=len, default=None)
//! ```
//!
//! The clumsy Rust. It compiles and mostly works, but please do not copy it:
//!
//! ```text
//! pub fn total_passing(scores: &Vec<u32>) -> u32 {
//!     let mut total = 0;
//!     for i in 0..scores.len() {
//!         if scores[i] >= 50 {
//!             total = total + scores[i];
//!         }
//!     }
//!     return total;
//! }
//!
//! pub fn longest_word(words: &Vec<String>) -> String {
//!     let mut best = words[0].clone(); // panics on an empty list
//!     for i in 1..words.len() {
//!         if words[i].len() > best.len() {
//!             best = words[i].clone();
//!         }
//!     }
//!     return best;
//! }
//! ```
//!
//! Note the new signatures: `&[T]` (a slice) accepts a `Vec`, an array or part
//! of either, and `Option<&str>` can say "there is no word" without panicking.
//!
//! Run: `cargo test --offline -p idioms --test ex01`

/// Sum of the scores that are 50 or more. No scores gives 0.
pub fn total_passing(scores: &[u32]) -> u32 {
    todo!()
}

/// The longest word (counted in bytes). On a tie, the first one wins.
/// `None` when there are no words.
pub fn longest_word(words: &[String]) -> Option<&str> {
    todo!()
}
