//! Exercise 04: returning references, and one lifetime annotation.
//!
//! Goal: return a view INTO the input instead of a new copy.
//!
//! Python equivalent (Python would return a new string or a shared object):
//!
//! ```text
//! def first_word(text):
//!     words = text.split()
//!     return words[0] if words else ""
//!
//! def longer(a, b):
//!     return a if len(a) >= len(b) else b
//!
//! def first_long(words, minimum):
//!     for w in words:
//!         if len(w) >= minimum:
//!             return w
//!     return None
//! ```
//!
//! `longer` has two input references, so the compiler cannot guess which one the
//! result comes from (error E0106). The `<'a>` written below answers that: "the
//! result is valid only as long as BOTH inputs are". You just fill in the body.
//!
//! Run: `cargo test --offline -p ownership --test ex04`

/// The first word of `text`, or `""` if there is none.
/// No annotation needed: there is only one reference it could come from.
/// Tip: `text.split_whitespace()` yields the words as `&str`.
pub fn first_word(text: &str) -> &str {
    todo!()
}

/// The longer of the two strings. On a tie, `a`.
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}

/// The first word with at least `minimum` bytes, borrowed from the list.
pub fn first_long(words: &[String], minimum: usize) -> Option<&str> {
    todo!()
}
