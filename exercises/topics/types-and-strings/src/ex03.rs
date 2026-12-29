//! Exercise 03: `String` and `&str`.
//!
//! Goal: borrow text as `&str` when you only read it, and return a `String`
//! when you build new text.
//!
//! Python equivalent:
//!     username = raw.strip().lower()
//!     path = folder + "/" + name
//!     first = (line.split() or [""])[0]
//!
//! Run: cargo test --offline -p types-and-strings --test ex03

/// Removes surrounding whitespace and lowercases: "  Alice " becomes "alice".
pub fn clean_username(raw: &str) -> String {
    todo!()
}

/// Joins a folder and a file name with a "/" between them.
pub fn join_path(folder: &str, name: &str) -> String {
    todo!()
}

/// The first word of `line`, or "" if there are no words.
/// The result is a view into `line`: nothing is copied.
pub fn first_word(line: &str) -> &str {
    todo!()
}
