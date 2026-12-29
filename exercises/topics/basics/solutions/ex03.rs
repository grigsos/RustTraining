//! Solution 03: integers and floats.

/// How many boxes of 6 can be filled completely.
pub fn full_boxes(eggs: u32) -> u32 {
    // `/` between integers throws away the remainder.
    eggs / 6
}

/// How many eggs are left after filling the boxes.
pub fn loose_eggs(eggs: u32) -> u32 {
    eggs % 6
}

/// The average of three whole numbers, with its decimals.
pub fn average(a: i32, b: i32, c: i32) -> f64 {
    let sum = a + b + c;
    // Convert first, then divide. `(sum / 3) as f64` would lose the decimals.
    sum as f64 / 3.0
}

/// Minutes and seconds, such as `02:05` for 125 seconds.
pub fn clock(seconds: u32) -> String {
    let minutes = seconds / 60;
    let rest = seconds % 60;
    // `:02` pads with zeros to two characters, as in Python.
    format!("{minutes:02}:{rest:02}")
}
