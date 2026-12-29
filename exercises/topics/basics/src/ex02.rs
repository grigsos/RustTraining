//! Exercise 02: `let`, `mut` and shadowing.
//!
//! Goal: build each result in small steps. In `bill`, use one `let mut`
//! variable. In `final_score`, reuse the name `score` with a new `let` per step.
//!
//! Python equivalent:
//!
//! ```text
//! def bill(coffees: int, cakes: int) -> int:
//!     total = 0
//!     total += coffees * 3
//!     total += cakes * 4
//!     return total
//!
//! def final_score(points: int, bonus: int) -> int:
//!     score = points
//!     score = score + bonus
//!     score = score * 2
//!     return score
//!
//! def swapped(a: int, b: int) -> str:
//!     a, b = b, a
//!     return f"a={a}, b={b}"
//! ```
//!
//! Run: `cargo test --offline -p basics --test ex02`

/// Total in euros: a coffee costs 3, a cake costs 4.
pub fn bill(coffees: u32, cakes: u32) -> u32 {
    todo!()
}

/// Add the bonus to the points, then double the result.
pub fn final_score(points: i32, bonus: i32) -> i32 {
    todo!()
}

/// Swap the two values, then report them as `a=2, b=1`.
pub fn swapped(a: i32, b: i32) -> String {
    todo!()
}
