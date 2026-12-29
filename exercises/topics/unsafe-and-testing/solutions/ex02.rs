//! Solution 02: panics and `#[should_panic]`.

/// `part` as a whole percentage of `whole`, rounded down.
///
/// Panics with "whole must not be zero" or "part must not exceed whole".
pub fn percent(part: u32, whole: u32) -> u32 {
    // `assert!(condition, "message")` panics when the condition is false.
    // Unlike Python's `assert`, it is never switched off.
    assert!(whole != 0, "whole must not be zero");
    assert!(part <= whole, "part must not exceed whole");

    // `part * 100` could overflow a u32, so do the sum in u64.
    (u64::from(part) * 100 / u64::from(whole)) as u32
}

/// Like `percent`, but `None` instead of a panic.
pub fn checked_percent(part: u32, whole: u32) -> Option<u32> {
    if whole == 0 || part > whole {
        None
    } else {
        Some(percent(part, whole))
    }
}
