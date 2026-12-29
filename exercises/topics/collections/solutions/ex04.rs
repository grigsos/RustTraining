//! Solution 04: `Vec`.

/// The squares of 1 to `n`.
pub fn squares(n: u32) -> Vec<u32> {
    let mut result = Vec::new();
    for i in 1..=n {
        result.push(i * i);
    }
    result
}

/// A sorted copy.
pub fn sorted_copy(values: &[i32]) -> Vec<i32> {
    let mut copy = values.to_vec();
    // `sort` works in place and returns nothing, like `list.sort()`.
    copy.sort();
    copy
}

/// Each value once, first appearance first.
pub fn unique(values: &[i32]) -> Vec<i32> {
    let mut seen = Vec::new();
    for v in values.iter() {
        // `v` is a reference (`&i32`): `contains` wants one, `*v` is the number.
        if !seen.contains(v) {
            seen.push(*v);
        }
    }
    seen
}

/// Append `extra` to `target`.
pub fn add_all(target: &mut Vec<i32>, extra: &[i32]) {
    // The built-in shortcut for a loop of `push` calls.
    target.extend_from_slice(extra);
}
