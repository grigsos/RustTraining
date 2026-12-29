//! Solution 04: `TryFrom`.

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
        match n {
            1 => Ok(Month::January),
            2 => Ok(Month::February),
            3 => Ok(Month::March),
            // Any other number: hand it back so the caller can report it.
            other => Err(other),
        }
    }
}

/// 0 to 100 inclusive is a percentage.
impl TryFrom<i64> for Percent {
    type Error = RangeError;

    fn try_from(n: i64) -> Result<Self, Self::Error> {
        if n < 0 {
            Err(RangeError::Negative)
        } else if n > 100 {
            Err(RangeError::TooBig)
        } else {
            // `n as u8` would also compile, but `as` silently cuts off large
            // values. `u8::try_from` is the checked way to narrow a number.
            // It cannot fail here, yet `match` or `?` still handles the `Err`.
            match u8::try_from(n) {
                Ok(small) => Ok(Percent(small)),
                Err(_) => Err(RangeError::TooBig),
            }
        }
    }
}
