//! Solution 03: `ok_or` and `map_err`.

/// A "HH:MM" time as minutes since midnight.
pub fn minutes_since_midnight(text: &str) -> Result<u32, String> {
    // `split_once` gives an `Option`; `ok_or` makes it a `Result` so `?` works.
    let (hour_text, minute_text) = text.split_once(':').ok_or("missing ':'".to_string())?;
    // `map_err` swaps the library's `ParseIntError` for our own message.
    let hour: u32 = hour_text
        .parse()
        .map_err(|_| format!("bad hour: {hour_text}"))?;
    let minute: u32 = minute_text
        .parse()
        .map_err(|_| format!("bad minute: {minute_text}"))?;
    if hour > 23 || minute > 59 {
        return Err("out of range".to_string());
    }
    Ok(hour * 60 + minute)
}

/// The length of a time span within one day.
pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    // Our own errors are already `String`, so plain `?` is enough.
    let from = minutes_since_midnight(start)?;
    let to = minutes_since_midnight(end)?;
    // `u32` cannot go below zero, so check before subtracting.
    if to < from {
        return Err("ends before it starts".to_string());
    }
    Ok(to - from)
}
