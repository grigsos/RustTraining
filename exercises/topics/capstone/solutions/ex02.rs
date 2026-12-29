//! Solution 02: parsing with a custom error.

use std::str::FromStr;
use thiserror::Error;

/// What the money was spent on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Food,
    Travel,
    Rent,
    Other,
}

/// One thing you paid for, with the amount in whole cents.
#[derive(Debug, Clone, PartialEq)]
pub struct Expense {
    pub description: String,
    pub cents: u32,
    pub category: Category,
}

/// Everything that can be wrong with a line of input.
#[derive(Debug, PartialEq, Error)]
pub enum ParseError {
    #[error("the line is empty")]
    Empty,
    #[error("bad amount: {0}")]
    BadAmount(String),
    #[error("unknown category: {0}")]
    UnknownCategory(String),
    #[error("missing description")]
    MissingDescription,
}

impl FromStr for Category {
    type Err = ParseError;

    fn from_str(word: &str) -> Result<Self, Self::Err> {
        match word.to_lowercase().as_str() {
            "food" => Ok(Category::Food),
            "travel" => Ok(Category::Travel),
            "rent" => Ok(Category::Rent),
            "other" => Ok(Category::Other),
            _ => Err(ParseError::UnknownCategory(word.to_string())),
        }
    }
}

/// Turns `"12"`, `"12.5"` or `"12.50"` into cents.
pub fn parse_amount(text: &str) -> Result<u32, ParseError> {
    // A closure builds the error only when it is needed.
    let bad = || ParseError::BadAmount(text.to_string());
    let (whole, fraction) = match text.split_once('.') {
        Some((w, f)) if (1..=2).contains(&f.len()) => (w, f),
        Some(_) => return Err(bad()),
        None => (text, "0"),
    };
    // `parse` alone would accept a leading `+`, so check the characters.
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    if !digits(whole) || !digits(fraction) {
        return Err(bad());
    }
    let whole: u32 = whole.parse().map_err(|_| bad())?;
    let mut cents: u32 = fraction.parse().map_err(|_| bad())?;
    // "12.5" means 50 cents, not 5.
    if fraction.len() == 1 {
        cents *= 10;
    }
    // `checked_*` gives `None` on overflow instead of a wrong number.
    whole
        .checked_mul(100)
        .and_then(|c| c.checked_add(cents))
        .ok_or_else(bad)
}

/// Parses `amount category description`.
pub fn parse_line(line: &str) -> Result<Expense, ParseError> {
    // `split_whitespace` behaves like Python's `split()`.
    let mut words = line.split_whitespace();
    let amount = words.next().ok_or(ParseError::Empty)?;
    let cents = parse_amount(amount)?;
    let category: Category = words
        .next()
        .ok_or(ParseError::MissingDescription)?
        .parse()?;
    // The iterator remembers its place: only the description is left.
    let description = words.collect::<Vec<_>>().join(" ");
    if description.is_empty() {
        return Err(ParseError::MissingDescription);
    }
    Ok(Expense {
        description,
        cents,
        category,
    })
}
