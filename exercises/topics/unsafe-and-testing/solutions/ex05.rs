//! Solution 05: a safe wrapper around `unsafe`.

/// The first and last element, or `None` for an empty slice.
pub fn first_and_last(values: &[i32]) -> Option<(i32, i32)> {
    // This check is what makes the function safe to call.
    if values.is_empty() {
        return None;
    }
    let last = values.len() - 1;
    // SAFETY: the slice is not empty, so indexes 0 and `last` are in bounds.
    unsafe { Some((*values.get_unchecked(0), *values.get_unchecked(last))) }
}

/// The element at `index`, or `fallback` if there is none.
pub fn get_or(values: &[i32], index: usize, fallback: i32) -> i32 {
    if index >= values.len() {
        return fallback;
    }
    // SAFETY: `index < values.len()`, so the pointer stays inside the slice,
    // and the slice is borrowed, so its memory is still alive.
    unsafe { *values.as_ptr().add(index) }
}
