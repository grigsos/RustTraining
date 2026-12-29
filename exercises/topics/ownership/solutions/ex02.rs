//! Solution 02: shared borrows with `&`.

/// `words` is only borrowed: the caller still owns the list afterwards.
/// `&[String]` is a borrowed view (a slice), so a `&Vec<String>` fits.
pub fn total_chars(words: &[String]) -> usize {
    let mut total = 0;
    // Looping over a borrowed list lends out each word as a `&String`.
    for word in words {
        total += word.len();
    }
    total
}

/// Same idea: read through the borrow, return a plain number.
pub fn count_longer_than(words: &[String], limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}

/// Borrow with `&words`, finish building the text, then move `words` out.
pub fn report(words: Vec<String>) -> (String, Vec<String>) {
    let text = format!("{} words, {} chars", words.len(), total_chars(&words));
    (text, words)
}
