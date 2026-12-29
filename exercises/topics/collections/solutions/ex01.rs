//! Solution 01: tuples.

/// Hours, minutes and seconds.
pub fn split_seconds(total: u32) -> (u32, u32, u32) {
    // `/` between integers drops the remainder, like Python's `//`.
    (total / 3600, total % 3600 / 60, total % 60)
}

/// Halfway between two points.
pub fn midpoint(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    // Fields are numbered: `.0` is x, `.1` is y.
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}

/// A short sentence about a person.
pub fn describe(person: (&str, u32)) -> String {
    // Destructuring, like Python's unpacking.
    let (name, age) = person;
    format!("{name} is {age}")
}
