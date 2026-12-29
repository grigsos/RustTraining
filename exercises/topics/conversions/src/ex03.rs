//! Exercise 03: flexible parameters with `impl Into<String>` and `AsRef<str>`.
//!
//! Goal: write functions that accept both `&str` and `String`.
//! - `impl Into<String>`: "I will KEEP the text, give me something I can own."
//! - `impl AsRef<str>`: "I only READ the text, let me look at it as `&str`."
//!
//! Python equivalent (Python has only one string type, so none of this shows):
//!
//! ```text
//! class User:
//!     def __init__(self, name):
//!         self.name = name.strip()
//!
//! def shout(text):
//!     return text.upper() + "!"
//!
//! def total_chars(words):
//!     return sum(len(w) for w in words)
//! ```
//!
//! Run: `cargo test --offline -p conversions --test ex03`

#[derive(Debug)]
pub struct User {
    pub name: String,
}

impl User {
    /// Store `name` without the spaces around it.
    pub fn new(name: impl Into<String>) -> Self {
        todo!()
    }
}

/// The text in capitals with `!` at the end.
pub fn shout(text: impl AsRef<str>) -> String {
    todo!()
}

/// The number of characters (not bytes) in all the words together.
/// Works for `&[&str]` and for `&[String]`.
/// (`<S: AsRef<str>>` is a generic: `S` is any type you can view as `&str`.)
pub fn total_chars<S: AsRef<str>>(words: &[S]) -> usize {
    todo!()
}
