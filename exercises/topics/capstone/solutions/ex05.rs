//! Solution 05: `run_command` ties it together.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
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

/// Runs one line of input against the list.
pub fn run_command(expenses: &mut Vec<Expense>, line: &str) -> Result<String, CommandError> {
    let line = line.trim();
    // A command without an argument, such as `list`, gets an empty `rest`.
    let (command, rest) = line.split_once(' ').unwrap_or((line, ""));
    let rest = rest.trim();

    // Every arm gives a `String`, so the whole `match` is wrapped in one `Ok`.
    let reply = match command {
        "add" => {
            let expense = parse_expense(rest)?;
            let reply = format!("added: {expense}");
            // `push` moves the expense into the list, so format it first.
            expenses.push(expense);
            reply
        }
        "list" if expenses.is_empty() => "no expenses yet".to_string(),
        "list" => expenses
            .iter()
            .enumerate()
            .map(|(i, e)| format!("{}. {e}", i + 1))
            .collect::<Vec<_>>()
            .join("\n"),
        "total" => {
            let cents = expenses.iter().map(|e| e.cents).sum();
            format!("total: {}", money(cents))
        }
        "summary" => summary(expenses),
        "remove" => {
            // `checked_sub` rejects 0, and the filter rejects numbers past the end.
            let index = rest
                .parse::<usize>()
                .ok()
                .and_then(|n| n.checked_sub(1))
                .filter(|&i| i < expenses.len())
                .ok_or_else(|| CommandError::NoSuchExpense(rest.to_string()))?;
            format!("removed: {}", expenses.remove(index))
        }
        "save" => serde_json::to_string(expenses)?,
        "load" => {
            // If parsing fails, `?` returns before the old list is touched.
            *expenses = serde_json::from_str(rest)?;
            format!("loaded {} expense(s)", expenses.len())
        }
        _ => return Err(CommandError::Unknown(command.to_string())),
    };
    Ok(reply)
}

/// One `category: amount` line per used category, biggest first.
fn summary(expenses: &[Expense]) -> String {
    if expenses.is_empty() {
        return "no expenses yet".to_string();
    }
    // A `BTreeMap` iterates in key order, unlike a `HashMap`.
    let mut totals = BTreeMap::new();
    for e in expenses {
        *totals.entry(e.category).or_insert(0) += e.cents;
    }
    let mut pairs: Vec<(Category, u32)> = totals.into_iter().collect();
    // The sort is stable, so equal totals stay in category order. `Reverse` flips it.
    pairs.sort_by_key(|&(_, cents)| std::cmp::Reverse(cents));
    pairs
        .iter()
        .map(|&(category, cents)| format!("{category}: {}", money(cents)))
        .collect::<Vec<_>>()
        .join("\n")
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
