//! Solution 03: `sum`, `fold`, `any` and `all`.

/// The lengths of all the words added together.
pub fn total_length(words: &[&str]) -> usize {
    // `sum` can produce several number types; the return type picks `usize`.
    words.iter().map(|w| w.len()).sum()
}

/// Is any number below zero?
pub fn has_negative(numbers: &[i32]) -> bool {
    // `any` stops at the first match, like Python's `any`.
    numbers.iter().any(|&n| n < 0)
}

/// Is every character a digit from 0 to 9?
pub fn all_digits(text: &str) -> bool {
    text.chars().all(|c| c.is_ascii_digit())
}

/// Join digits into a number: `[4, 0, 7]` gives `407`.
pub fn digits_to_number(digits: &[u32]) -> u32 {
    // The starting value comes first, then `|so_far, item|`.
    digits.iter().fold(0, |acc, &d| acc * 10 + d)
}
