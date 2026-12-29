//! Solution 05: nested loops and labelled `break`.

/// The first factor pair of `target` within `limit`, or `(0, 0)`.
pub fn factor_pair(target: u32, limit: u32) -> (u32, u32) {
    // A `for` loop cannot `break` with a value, so store the answer outside.
    let mut found = (0, 0);
    'outer: for a in 2..=limit {
        // Starting `b` at `a` skips mirrored pairs such as (4, 3).
        for b in a..=limit {
            if a * b == target {
                found = (a, b);
                break 'outer;
            }
        }
    }
    found
}

/// Where the running total first passes `threshold`.
pub fn first_sum_above(threshold: u32) -> (u32, u32) {
    let mut total = 0;
    let mut row = 1;
    // A labelled `loop` can carry a value out from any depth.
    'rows: loop {
        for col in 1..=row {
            total += col;
            if total > threshold {
                break 'rows (row, col);
            }
        }
        row += 1;
    }
}
