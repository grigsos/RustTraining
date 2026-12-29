//! Stage 05: `run_command`, the whole tracker.
//!
//! Goal: read one line of input, change the list if needed, and return the text
//! to show. The first word is the command, the rest is its argument.
//!
//! | Input                 | Reply                                             |
//! |-----------------------|---------------------------------------------------|
//! | `add 12.5 food lunch` | `added: 12.50 food: lunch`                        |
//! | `list`                | `1. 12.50 food: lunch`, one line per expense      |
//! | `total`               | `total: 12.50`                                    |
//! | `summary`             | `food: 12.50` per used category, biggest first    |
//! | `remove 1`            | `removed: 12.50 food: lunch` (numbers start at 1) |
//! | `save`                | the list as compact JSON                          |
//! | `load <json>`         | `loaded 2 expense(s)`, replacing the list         |
//!
//! `list` and `summary` on an empty list reply `no expenses yet`. Equal totals
//! in `summary` follow category order. A failed command changes nothing.
//!
//! Python equivalent:
//!
//! ```text
//! def run_command(expenses, line):
//!     command, _, rest = line.strip().partition(" ")
//!     match command:
//!         case "add": ...
//!         case "list": ...
//!         case _: raise Unknown(command)
//! ```
//!
//! Run: `cargo test --offline -p capstone --test ex05`
//! Then play with it: `cargo run --offline -p capstone`

use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

/// What the money was spent on. `Ord` orders the variants as written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Food,
    Travel,
    Rent,
    Other,
}

/// One thing you paid for, with the amount in whole cents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Expense {
    pub description: String,
    pub cents: u32,
    pub category: Category,
}

/// Why a command failed.
#[derive(Debug, Error)]
pub enum CommandError {
    #[error("unknown command: {0:?}")]
    Unknown(String),
    #[error("expected: add <amount> <food|travel|rent|other> <description>")]
    BadExpense,
    #[error("no expense number {0:?}")]
    NoSuchExpense(String),
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
}

/// Runs one line of input against the list. See the table at the top.
///
/// Errors: `Unknown` (the command word, also for a blank line), `BadExpense`,
/// `NoSuchExpense` (the argument as typed) and `Json`.
pub fn run_command(expenses: &mut Vec<Expense>, line: &str) -> Result<String, CommandError> {
    todo!()
}

// ----- Given code: ready to use, no need to change it. -----

/// `1250` becomes `"12.50"`.
pub fn money(cents: u32) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Category::Food => "food",
            Category::Travel => "travel",
            Category::Rent => "rent",
            Category::Other => "other",
        };
        f.write_str(name)
    }
}

impl fmt::Display for Expense {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let amount = money(self.cents);
        write!(f, "{amount} {}: {}", self.category, self.description)
    }
}

/// Parses the text after `add`, such as `"12.50 food lunch"`.
/// (This is a short cousin of stage 02: try that one before reading it.)
pub fn parse_expense(text: &str) -> Result<Expense, CommandError> {
    let bad = || CommandError::BadExpense;
    let mut words = text.split_whitespace();
    let amount = words.next().ok_or_else(bad)?;
    let (whole, fraction) = amount.split_once('.').unwrap_or((amount, "00"));
    let digits = |s: &str| s.chars().all(|c| c.is_ascii_digit());
    if !digits(whole) || !digits(fraction) || !(1..=2).contains(&fraction.len()) {
        return Err(bad());
    }
    // Pad "5" to "50", then read "12" + "50" as 1250 cents.
    let cents = format!("{whole}{fraction:0<2}")
        .parse()
        .map_err(|_| bad())?;
    let category = match words.next() {
        Some("food") => Category::Food,
        Some("travel") => Category::Travel,
        Some("rent") => Category::Rent,
        Some("other") => Category::Other,
        _ => return Err(bad()),
    };
    let description = words.collect::<Vec<_>>().join(" ");
    if whole.is_empty() || description.is_empty() {
        return Err(bad());
    }
    Ok(Expense {
        description,
        cents,
        category,
    })
}
