//! Solution 04: chars and bytes.

pub fn extra_bytes(s: &str) -> usize {
    // `len` counts bytes. `chars().count()` walks the string and counts characters.
    s.len() - s.chars().count()
}

pub fn initials(first: &str, last: &str) -> String {
    let a = first.chars().next().unwrap_or('?');
    let b = last.chars().next().unwrap_or('?');
    format!("{a}{b}")
}

pub fn shorten(s: &str, limit: usize) -> String {
    // Slicing with `&s[..limit]` counts bytes and can panic in the middle of
    // a character. `take` counts characters.
    s.chars().take(limit).collect()
}
