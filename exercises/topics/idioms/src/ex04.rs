//! Exercise 04: `Result` and `?` instead of `unwrap` everywhere.
//!
//! Goal: read lines such as "ada:90" and report bad input as a value that the
//! caller can handle, not as a crash.
//!
//! Python equivalent:
//!
//! ```text
//! def parse_entry(line):
//!     name, sep, score = line.partition(":")
//!     if not sep:
//!         raise MissingColon(line)
//!     try:
//!         return name.strip(), int(score.strip())
//!     except ValueError:
//!         raise BadScore(score.strip())
//!
//! def total_score(text):
//!     return sum(parse_entry(line)[1] for line in text.splitlines() if line.strip())
//! ```
//!
//! The clumsy Rust. It compiles and works only on perfect input:
//!
//! ```text
//! pub fn parse_entry(line: String) -> (String, u32) {
//!     let parts: Vec<&str> = line.split(':').collect();
//!     let name = parts.get(0).unwrap().trim().to_string();
//!     let score = parts.get(1).unwrap().trim().parse::<u32>().unwrap();
//!     return (name.clone(), score);
//! }
//!
//! pub fn total_score(text: String) -> u32 {
//!     let lines: Vec<&str> = text.lines().collect();
//!     let mut total = 0;
//!     for i in 0..lines.len() {
//!         if lines[i].trim() != "" {
//!             total += parse_entry(lines[i].to_string()).1;
//!         }
//!     }
//!     return total;
//! }
//! ```
//!
//! Run: `cargo test --offline -p idioms --test ex04`

/// Why a line could not be read.
#[derive(Debug, PartialEq)]
pub enum EntryError {
    /// The line has no ':'. Holds the whole line.
    MissingColon(String),
    /// The text after ':' is not a whole number. Holds that text, trimmed.
    BadScore(String),
}

/// Split "name:score" at the first ':' and trim both parts.
pub fn parse_entry(line: &str) -> Result<(&str, u32), EntryError> {
    todo!()
}

/// Sum of all scores, one entry per line. Blank lines are skipped.
/// The first bad line stops the work and its error is returned.
pub fn total_score(text: &str) -> Result<u32, EntryError> {
    todo!()
}
