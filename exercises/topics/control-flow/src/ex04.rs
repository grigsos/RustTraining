//! Exercise 04: `match` on integers and tuples.
//!
//! Goal: replace `if`/`elif` chains with `match`. The compiler checks that
//! every possible value is covered, so you usually finish with `_`.
//!
//! Python equivalent (3.10+):
//!
//! ```text
//! def days_in_month(month, leap):
//!     match month:
//!         case 2:
//!             return 29 if leap else 28
//!         case 4 | 6 | 9 | 11:
//!             return 30
//!         case 1 | 3 | 5 | 7 | 8 | 10 | 12:
//!             return 31
//!         case _:
//!             return 0
//!
//! def where_is(x, y):
//!     match (x, y):
//!         case (0, 0):
//!             return "origin"
//!         case (_, 0):
//!             return "x-axis"
//!         case (0, _):
//!             return "y-axis"
//!         case _ if x > 0 and y > 0:
//!             return "first quadrant"
//!         case _:
//!             return "elsewhere"
//! ```
//!
//! Run: `cargo test --offline -p control-flow --test ex04`

/// Number of days in `month` (1 to 12). Any other month number gives 0.
pub fn days_in_month(month: u32, leap: bool) -> u32 {
    todo!()
}

/// "origin", "x-axis", "y-axis", "first quadrant" or "elsewhere".
pub fn where_is(x: i32, y: i32) -> &'static str {
    todo!()
}
