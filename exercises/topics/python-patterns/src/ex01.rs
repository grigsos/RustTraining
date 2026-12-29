//! Exercise 01: a `@dataclass` becomes a `struct` with derives.
//!
//! Goal: build a small record type and give it behaviour. The `derive` line
//! writes what `@dataclass` writes for you: printing (`Debug`), copying
//! (`Clone`) and `==` (`PartialEq`). `Default` gives every field its zero value.
//!
//! Python original:
//!
//! ```text
//! from dataclasses import dataclass, replace
//!
//! @dataclass
//! class Book:
//!     title: str = ""
//!     author: str = ""
//!     pages: int = 0
//!     read: bool = False
//!
//!     def summary(self):
//!         mark = "read" if self.read else "unread"
//!         return f"{self.title} by {self.author} ({self.pages} pages, {mark})"
//!
//!     def finished(self):
//!         return replace(self, read=True)
//!
//! def draft(title):
//!     return Book(title=title)
//! ```
//!
//! Run: `cargo test --offline -p python-patterns --test ex01`

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Book {
    pub title: String,
    pub author: String,
    pub pages: u32,
    pub read: bool,
}

impl Book {
    /// A new, unread book. (There is no automatic constructor: you write `new`.)
    pub fn new(title: &str, author: &str, pages: u32) -> Self {
        todo!()
    }

    /// For example: `Dune by Frank Herbert (412 pages, unread)`.
    pub fn summary(&self) -> String {
        todo!()
    }

    /// A copy marked as read. The original does not change.
    pub fn finished(&self) -> Book {
        todo!()
    }
}

/// A book with only a title; every other field keeps its default.
/// Try `..Default::default()` inside the struct literal.
pub fn draft(title: &str) -> Book {
    todo!()
}
