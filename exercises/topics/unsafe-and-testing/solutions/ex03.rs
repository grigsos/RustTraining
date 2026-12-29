//! Solution 03: edge cases and table-driven tests.

/// Price by weight, or `None` when the parcel cannot be sent.
pub fn shipping_cost(grams: u32) -> Option<u32> {
    // Range patterns make each boundary visible; `..=` includes the end.
    match grams {
        0 => None,
        1..=500 => Some(4),
        501..=2000 => Some(7),
        2001..=20_000 => Some(15),
        _ => None,
    }
}

/// Lowercase words joined by single `-`.
pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            // One dash per gap, and never at the start.
            slug.push('-');
        }
    }
    // The title may have ended with a gap.
    if slug.ends_with('-') {
        slug.pop();
    }
    slug
}
