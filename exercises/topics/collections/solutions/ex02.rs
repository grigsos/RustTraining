//! Solution 02: arrays and slices.

/// The sum of all the values.
pub fn total(values: &[i32]) -> i32 {
    let mut result = 0;
    for v in values.iter() {
        result += v;
    }
    result
}

/// At most the first three values.
pub fn first_three(values: &[i32]) -> &[i32] {
    // Unlike Python, slicing past the end panics, so check the length first.
    if values.len() < 3 {
        values
    } else {
        &values[..3]
    }
}

/// Saturday and Sunday.
pub fn weekend(week: &[i32; 7]) -> &[i32] {
    // No copy: the result points into `week`.
    &week[5..]
}

/// The position and value of the highest temperature.
pub fn warmest_day(week: &[i32; 7]) -> (usize, i32) {
    let mut best = 0;
    for i in 1..week.len() {
        // `>` and not `>=`, so the earliest day wins a tie.
        if week[i] > week[best] {
            best = i;
        }
    }
    (best, week[best])
}
