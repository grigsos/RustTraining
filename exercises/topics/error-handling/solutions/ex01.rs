//! Solution 01: `Result` and `match`.

/// Integer division that returns its failure.
pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        // `.to_string()` turns the literal into an owned `String`.
        Err("cannot divide by zero".to_string())
    } else {
        Ok(a / b)
    }
}

/// Turns either outcome into a sentence.
pub fn describe(a: i32, b: i32) -> String {
    // `match` must cover both `Ok` and `Err`: you cannot forget the failure.
    match divide(a, b) {
        Ok(q) => format!("{a} / {b} = {q}"),
        Err(message) => format!("error: {message}"),
    }
}
