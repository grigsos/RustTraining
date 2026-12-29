//! Exercise 04: `TryFrom`, a conversion that can fail.
//!
//! Goal: only let valid values become your types. `try_from` returns a
//! `Result`, so the caller cannot forget the bad case.
//!
//! Python equivalent:
//!
//! ```text
//! class Month(Enum):   # only Q1 is listed, to keep it short
//!     JANUARY = 1
//!     FEBRUARY = 2
//!     MARCH = 3
//!
//! Month(2)   # Month.FEBRUARY
//! Month(9)   # raises ValueError
//!
//! class Percent:
//!     def __init__(self, n):
//!         if n < 0:
//!             raise ValueError("negative")
//!         if n > 100:
//!             raise ValueError("too big")
//!         self.value = n
//! ```
//!
//! Run: `cargo test --offline -p conversions --test ex04`

#[derive(Debug, PartialEq)]
pub enum Month {
    January,
    February,
    March,
}

#[derive(Debug, PartialEq)]
pub struct Percent(pub u8);

#[derive(Debug, PartialEq)]
pub enum RangeError {
    Negative,
    TooBig,
}

/// 1, 2 and 3 are months. For anything else, the error is the number itself.
impl TryFrom<u8> for Month {
    type Error = u8;

    fn try_from(n: u8) -> Result<Self, Self::Error> {
        todo!()
    }
}

/// 0 to 100 inclusive is a percentage.
impl TryFrom<i64> for Percent {
    type Error = RangeError;

    fn try_from(n: i64) -> Result<Self, Self::Error> {
        todo!()
    }
}
