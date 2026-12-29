//! Exercise 04: `bool` and `if` expressions.
//!
//! Goal: make decisions. In Rust, `if` produces a value, and the words for
//! `and`, `or`, `not` are `&&`, `||`, `!`.
//!
//! Python equivalent:
//!
//! ```text
//! def is_even(n: int) -> bool:
//!     return n % 2 == 0
//!
//! def larger(a: int, b: int) -> int:
//!     return a if a > b else b
//!
//! def ticket_price(age: int, is_student: bool) -> int:
//!     if age < 6:
//!         return 0
//!     elif age >= 65 or is_student:
//!         return 7
//!     else:
//!         return 10
//!
//! def is_leap_year(year: int) -> bool:
//!     return year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)
//! ```
//!
//! Run: `cargo test --offline -p basics --test ex04`

/// True when `n` can be divided by 2.
pub fn is_even(n: i32) -> bool {
    todo!()
}

/// The larger of the two numbers. Write it with `if`.
pub fn larger(a: i32, b: i32) -> i32 {
    todo!()
}

/// Free under 6. Otherwise 7 for students and people 65 or over, else 10.
pub fn ticket_price(age: u32, is_student: bool) -> u32 {
    todo!()
}

/// Every 4th year, except centuries, except every 400th year.
pub fn is_leap_year(year: u32) -> bool {
    todo!()
}
