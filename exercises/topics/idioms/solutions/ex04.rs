//! Solution 04: `Result` and `?` instead of `unwrap` everywhere.

/// Why a line could not be read.
#[derive(Debug, PartialEq)]
pub enum EntryError {
    /// The line has no ':'. Holds the whole line.
    MissingColon(String),
    /// The text after ':' is not a whole number. Holds that text, trimmed.
    BadScore(String),
}

/// Split "name:score" at the first ':' and trim both parts.
pub fn parse_entry(line: &str) -> Result<(&str, u32), EntryError> {
    // `split_once` is Python's `partition`. `ok_or_else` turns the `Option`
    // into a `Result`, and `?` returns early if it is an error.
    let (name, score) = line
        .split_once(':')
        .ok_or_else(|| EntryError::MissingColon(line.to_string()))?;
    let score = score.trim();
    // `map_err` swaps the parser's error for our own.
    let number = score
        .parse()
        .map_err(|_| EntryError::BadScore(score.to_string()))?;
    // The name borrows from `line`, so no copy is needed.
    Ok((name.trim(), number))
}

/// Sum of all scores, one entry per line.
pub fn total_score(text: &str) -> Result<u32, EntryError> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| parse_entry(line).map(|(_, score)| score))
        // Summing into a `Result` stops at the first `Err`.
        .sum()
}
