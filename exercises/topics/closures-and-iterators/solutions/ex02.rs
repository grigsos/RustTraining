//! Solution 02: `map`, `filter`, `collect`, and `iter` vs `into_iter`.

/// The squares of the even numbers, in their original order.
pub fn even_squares(numbers: &[i32]) -> Vec<i32> {
    // Nothing runs until `collect`, like a Python generator expression.
    // The return type tells `collect` to build a `Vec<i32>`.
    numbers
        .iter()
        .filter(|&&n| n % 2 == 0) // filter sees `&&i32`: a look at a `&i32`
        .map(|&n| n * n)
        .collect()
}

/// Every word in upper case with "!" added. The caller keeps `words`.
pub fn shout(words: &[String]) -> Vec<String> {
    // `iter` gives `&String`; `to_uppercase` makes a new `String`.
    words.iter().map(|w| w.to_uppercase() + "!").collect()
}

/// The words that are at least `min_len` bytes long.
pub fn keep_long(words: Vec<String>, min_len: usize) -> Vec<String> {
    // `into_iter` gives owned `String`s, so they move straight into the
    // new list without being copied.
    words.into_iter().filter(|w| w.len() >= min_len).collect()
}
