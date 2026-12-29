//! Solution 04: generic functions with trait bounds.

use std::fmt::Display;

/// The largest item, or `None` for an empty slice.
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    // `?` returns `None` right away if the slice is empty.
    let mut best = *items.first()?;
    for &item in items {
        // `>` needs `PartialOrd`. Taking `item` out by value needs `Copy`.
        if item > best {
            best = item;
        }
    }
    Some(best)
}

/// How many items are equal to `wanted`.
pub fn count_of<T: PartialEq>(items: &[T], wanted: &T) -> usize {
    let mut count = 0;
    for item in items {
        // Here `item` and `wanted` are both `&T`, so nothing is moved.
        if item == wanted {
            count += 1;
        }
    }
    count
}

/// Every item in square brackets, joined.
pub fn bracketed<T: Display>(items: &[T]) -> String {
    let mut out = String::new();
    for item in items {
        // `{item}` compiles only because of the `Display` bound.
        out.push_str(&format!("[{item}]"));
    }
    out
}
