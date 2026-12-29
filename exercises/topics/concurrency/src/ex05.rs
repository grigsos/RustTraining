//! Exercise 05: easy parallel loops with rayon.
//!
//! Goal: spread work over your CPU cores without creating threads yourself.
//! Write a normal iterator chain, but start it with `par_iter()` instead of
//! `iter()`. rayon is an external crate, already set up for this exercise.
//!
//! Python equivalent:
//!
//! ```text
//! def cubes(numbers):
//!     with multiprocessing.Pool() as pool:
//!         return pool.map(cube, numbers)       # results keep their order
//!
//! def count_long_words(words, min_len):
//!     return sum(1 for w in words if len(w) >= min_len)
//!
//! def sum_of_even_squares(limit):
//!     return sum(n * n for n in range(1, limit + 1) if n % 2 == 0)
//! ```
//!
//! You will need: `use rayon::prelude::*;`
//!
//! Run: `cargo test --offline -p concurrency --test ex05`

/// Each number to the power 3, in the same order.
pub fn cubes(numbers: &[u64]) -> Vec<u64> {
    todo!()
}

/// How many words have at least `min_len` bytes.
pub fn count_long_words(words: &[&str], min_len: usize) -> usize {
    todo!()
}

/// The sum of the squares of the even numbers from 1 to `limit`.
/// Ranges have no `iter()`: use `(1..=limit).into_par_iter()`.
pub fn sum_of_even_squares(limit: u64) -> u64 {
    todo!()
}
