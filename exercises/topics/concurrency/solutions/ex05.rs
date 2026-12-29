//! Solution 05: easy parallel loops with rayon.

// The "prelude" brings `par_iter` and friends into scope.
use rayon::prelude::*;

/// `map` then `collect`, exactly as with a normal iterator.
pub fn cubes(numbers: &[u64]) -> Vec<u64> {
    // The work may happen in any order, but `collect` keeps the input order.
    numbers.par_iter().map(|n| n * n * n).collect()
}

/// Filter and count.
pub fn count_long_words(words: &[&str], min_len: usize) -> usize {
    words.par_iter().filter(|w| w.len() >= min_len).count()
}

/// A range is turned into a parallel iterator with `into_par_iter`.
pub fn sum_of_even_squares(limit: u64) -> u64 {
    (1..=limit)
        .into_par_iter()
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .sum()
}
