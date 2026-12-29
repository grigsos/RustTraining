//! Exercise 02: borrow instead of `String` and `clone`.
//!
//! Goal: take `&str`, return a new `String` only when you really build one.
//!
//! Python equivalent:
//!
//! ```text
//! def greeting(name):
//!     name = name.strip()
//!     return f"Hello, {name or 'stranger'}!"
//!
//! def initials(full_name):
//!     return "".join(part[0].upper() for part in full_name.split())
//! ```
//!
//! The clumsy Rust. It compiles and mostly works, but please do not copy it:
//!
//! ```text
//! pub fn greeting(name: String) -> String {
//!     let mut name2 = name.clone().trim().to_string();
//!     if name2.len() == 0 {
//!         name2 = String::from("stranger");
//!     }
//!     let mut result = String::from("Hello, ");
//!     result = result + &name2.clone();
//!     result = result + "!";
//!     return result;
//! }
//!
//! pub fn initials(full_name: String) -> String {
//!     let parts: Vec<&str> = full_name.split(' ').collect();
//!     let mut result = String::new();
//!     for i in 0..parts.len() {
//!         // panics on a double space, and on "Émile" (É is 2 bytes)
//!         result = result + &parts[i][0..1].to_uppercase();
//!     }
//!     return result;
//! }
//! ```
//!
//! A `&str` parameter accepts both `"literal"` and `&some_string`, and the
//! caller keeps ownership.
//!
//! Run: `cargo test --offline -p idioms --test ex02`

/// "Hello, NAME!" with surrounding whitespace removed from NAME.
/// A blank name is greeted as "stranger".
pub fn greeting(name: &str) -> String {
    todo!()
}

/// The first character of every word, in upper case: "ada lovelace" gives "AL".
pub fn initials(full_name: &str) -> String {
    todo!()
}
