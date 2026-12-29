//! Solution 02: the `?` operator.

use std::num::ParseIntError;

/// The sum of two numbers written as text.
pub fn add_texts(a: &str, b: &str) -> Result<i32, ParseIntError> {
    // The type after `let` tells `parse` what to produce.
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    // The success value still has to be wrapped in `Ok`.
    Ok(x + y)
}

/// The sum of all the numbers, or the first parse error.
pub fn sum_all(texts: &[&str]) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for text in texts {
        // `::<i32>` is the other way to tell `parse` the type.
        total += text.parse::<i32>()?;
    }
    Ok(total)
}

/// The sum, with 0 as the fallback.
// Clippy would suggest `.unwrap_or(0)`; the long form is the practice here.
#[allow(clippy::manual_unwrap_or, clippy::manual_unwrap_or_default)]
pub fn add_or_zero(a: &str, b: &str) -> i32 {
    // Here the error stops travelling: we decide what it means.
    match add_texts(a, b) {
        Ok(sum) => sum,
        Err(_) => 0,
    }
}
