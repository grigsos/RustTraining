//! Solution 01: numbers and casts.

pub fn average(total: u32, games: u32) -> f64 {
    // Cast BEFORE dividing: `total / games` on integers throws the fraction away.
    // `f64::from` is for conversions that can never lose information.
    f64::from(total) / f64::from(games)
}

pub fn to_cents(dollars: f64) -> u64 {
    // `as` cuts towards zero, so round first (19.99 * 100.0 is 1998.999...).
    (dollars * 100.0).round() as u64
}

pub fn low_byte(n: u32) -> u8 {
    // Casting to a smaller integer keeps only the low bits, without any error.
    n as u8
}
