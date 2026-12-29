//! Solution 01: a dataclass as a struct with derives.

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Book {
    pub title: String,
    pub author: String,
    pub pages: u32,
    pub read: bool,
}

impl Book {
    /// A new, unread book.
    pub fn new(title: &str, author: &str, pages: u32) -> Self {
        Book {
            // The struct owns its text, so copy the borrowed `&str`.
            title: title.to_string(),
            author: author.to_string(),
            pages, // short for `pages: pages`
            read: false,
        }
    }

    /// One line describing the book.
    pub fn summary(&self) -> String {
        let mark = if self.read { "read" } else { "unread" };
        format!(
            "{} by {} ({} pages, {mark})",
            self.title, self.author, self.pages
        )
    }

    /// A copy marked as read.
    pub fn finished(&self) -> Book {
        // `..self.clone()` fills the remaining fields, like `replace()`.
        Book {
            read: true,
            ..self.clone()
        }
    }
}

/// A book with only a title.
pub fn draft(title: &str) -> Book {
    Book {
        title: title.to_string(),
        ..Default::default()
    }
}
