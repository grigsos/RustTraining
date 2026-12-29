//! Solution 03: `impl Into<String>` and `AsRef<str>`.

#[derive(Debug)]
pub struct User {
    pub name: String,
}

impl User {
    /// Store `name` without the spaces around it.
    pub fn new(name: impl Into<String>) -> Self {
        // `.into()` turns a `&str` into a new `String`; a `String` passes
        // through unchanged.
        let name: String = name.into();
        // `trim` borrows from `name`, so copy the result into an owned value.
        Self {
            name: name.trim().to_string(),
        }
    }
}

/// The text in capitals with `!` at the end.
pub fn shout(text: impl AsRef<str>) -> String {
    // `as_ref()` gives a `&str` view without copying the input.
    let mut loud = text.as_ref().to_uppercase();
    loud.push('!');
    loud
}

/// The number of characters (not bytes) in all the words together.
/// Works for `&[&str]` and for `&[String]`.
/// (`<S: AsRef<str>>` is a generic: `S` is any type you can view as `&str`.)
pub fn total_chars<S: AsRef<str>>(words: &[S]) -> usize {
    let mut total = 0;
    for word in words {
        // `len()` would count bytes; `chars().count()` counts characters.
        total += word.as_ref().chars().count();
    }
    total
}
