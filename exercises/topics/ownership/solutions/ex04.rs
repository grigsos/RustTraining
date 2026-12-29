//! Solution 04: returning references, and one lifetime annotation.

/// The result is a slice of `text`: nothing is copied.
pub fn first_word(text: &str) -> &str {
    // `next()` gives an `Option`; `unwrap_or` supplies the value for `None`.
    text.split_whitespace().next().unwrap_or("")
}

/// `'a` is a name for "how long the borrowed text stays around". It does not
/// change what the code does; it only describes it to the compiler.
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

/// `Some(word)` borrows from `words`, so the list must outlive the result.
pub fn first_long(words: &[String], minimum: usize) -> Option<&str> {
    for word in words {
        if word.len() >= minimum {
            return Some(word); // `&String` turns into `&str` here
        }
    }
    None
}
