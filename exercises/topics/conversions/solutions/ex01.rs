//! Solution 01: `From` and `Into`.

#[derive(Debug, PartialEq)]
pub struct Hours(pub u32);

#[derive(Debug, PartialEq)]
pub struct Minutes(pub u32);

/// Stored as `u64` so that large inputs do not overflow.
#[derive(Debug, PartialEq)]
pub struct Seconds(pub u64);

// Write `From`, never `Into`: the standard library derives `Into` from it.
impl From<Minutes> for Seconds {
    fn from(m: Minutes) -> Self {
        // Widen first, then multiply, so the multiplication happens in u64.
        Seconds(u64::from(m.0) * 60)
    }
}

impl From<Hours> for Seconds {
    fn from(h: Hours) -> Self {
        Seconds(u64::from(h.0) * 3600)
    }
}

/// Add a small `u32` bonus to a big `u64` total.
pub fn add_bonus(total: u64, bonus: u32) -> u64 {
    // u32 -> u64 can never lose data, so `From` exists for it.
    total + u64::from(bonus)
}
