//! Solution 03: `String` and `&str`.

pub fn clean_username(raw: &str) -> String {
    // `trim` only narrows the view (&str). `to_lowercase` builds a new String.
    raw.trim().to_lowercase()
}

pub fn join_path(folder: &str, name: &str) -> String {
    // You could also write `format!("{folder}/{name}")`.
    let mut path = String::from(folder);
    path.push('/'); // single quotes: one char
    path.push_str(name); // a string slice
    path
}

pub fn first_word(line: &str) -> &str {
    // `next` gives `Some(word)`, or `None` if there is no word at all.
    line.split_whitespace().next().unwrap_or("")
}
