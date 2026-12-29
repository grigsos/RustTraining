//! Solution 01: iterators instead of index loops.

/// Sum of the scores that are 50 or more.
pub fn total_passing(scores: &[u32]) -> u32 {
    // The chain reads like the Python generator: filter, then sum.
    // `.copied()` turns `&u32` items into plain `u32`.
    scores.iter().copied().filter(|&s| s >= 50).sum()
}

/// The longest word, the first one on a tie.
pub fn longest_word(words: &[String]) -> Option<&str> {
    // `reduce` returns `None` for an empty iterator, so there is no special case.
    // (`max_by_key` also exists, but it keeps the LAST of equal items.)
    words
        .iter()
        .map(String::as_str) // borrow each String, no clone
        .reduce(|best, w| if w.len() > best.len() { w } else { best })
}
