//! Solution 04: JSON with serde.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// What the money was spent on.
// serde writes the code that converts to and from JSON at compile time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

/// Why loading failed.
#[derive(Debug, Error)]
pub enum StorageError {
    /// `#[from]` lets `?` turn a serde error into this variant.
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("expense {0:?} has a zero amount")]
    ZeroAmount(String),
}

/// The expenses as a JSON array.
pub fn to_json(expenses: &[Expense]) -> Result<String, serde_json::Error> {
    serde_json::to_string(expenses)
}

/// Reads and checks a JSON array.
pub fn from_json(text: &str) -> Result<Vec<Expense>, StorageError> {
    // The type on the left tells serde what to build. `?` converts the error.
    let expenses: Vec<Expense> = serde_json::from_str(text)?;
    // Valid JSON can still be bad data, so check our own rule.
    if let Some(e) = expenses.iter().find(|e| e.cents == 0) {
        return Err(StorageError::ZeroAmount(e.description.clone()));
    }
    Ok(expenses)
}

/// Loads, adds one, saves.
pub fn append(json: &str, expense: Expense) -> Result<String, StorageError> {
    let mut expenses = if json.trim().is_empty() {
        Vec::new()
    } else {
        from_json(json)?
    };
    expenses.push(expense);
    Ok(to_json(&expenses)?)
}
