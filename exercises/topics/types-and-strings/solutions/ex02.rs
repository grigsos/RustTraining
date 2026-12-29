//! Solution 02: integer overflow.

pub fn add_score(score: u32, points: u32) -> Option<u32> {
    // `checked_*` returns `Some(result)`, or `None` on overflow.
    score.checked_add(points)
}

pub fn volume_up(volume: u8, step: u8) -> u8 {
    // `saturating_*` sticks at the smallest or largest value of the type.
    volume.saturating_add(step)
}

pub fn next_ticket(current: u16) -> u16 {
    // `wrapping_*` goes round like a car's mileage counter.
    current.wrapping_add(1)
}

pub fn order_total(price: u32, quantity: u32) -> u32 {
    // `unwrap_or` takes the value out of `Some`, or uses the fallback for `None`.
    price.checked_mul(quantity).unwrap_or(0)
}
