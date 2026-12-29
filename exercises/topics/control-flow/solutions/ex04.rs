//! Solution 04: `match` on integers and tuples.

/// Number of days in `month`, or 0 for a number that is not a month.
pub fn days_in_month(month: u32, leap: bool) -> u32 {
    // `match` is an expression too, so there is no `return` anywhere.
    match month {
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        // `..=` works in patterns too. The 30-day months were caught above.
        1..=12 => 31,
        _ => 0,
    }
}

/// Where the point (x, y) lies.
pub fn where_is(x: i32, y: i32) -> &'static str {
    // Arms are tried from top to bottom, so put the most specific first.
    match (x, y) {
        (0, 0) => "origin",
        (_, 0) => "x-axis",
        (0, _) => "y-axis",
        // `(a, b)` names the two parts; the `if` after it is a "guard".
        (a, b) if a > 0 && b > 0 => "first quadrant",
        _ => "elsewhere",
    }
}
