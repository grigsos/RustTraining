//! Solution 04: `bool` and `if` expressions.

/// True when `n` can be divided by 2.
pub fn is_even(n: i32) -> bool {
    // A comparison is already a `bool`, so no `if` is needed.
    n % 2 == 0
}

/// The larger of the two numbers.
pub fn larger(a: i32, b: i32) -> i32 {
    // Rust has no `x if c else y`. A plain `if` gives back a value.
    if a > b { a } else { b }
}

/// Free under 6. Otherwise 7 for students and people 65 or over, else 10.
pub fn ticket_price(age: u32, is_student: bool) -> u32 {
    // Order matters: a 4-year-old must be caught by the first branch.
    if age < 6 {
        0
    } else if age >= 65 || is_student {
        7
    } else {
        10
    }
}

/// Every 4th year, except centuries, except every 400th year.
pub fn is_leap_year(year: u32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}
