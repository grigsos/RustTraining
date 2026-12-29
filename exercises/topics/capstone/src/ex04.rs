//! Stage 04: saving and loading JSON with serde.
//!
//! Goal: turn expenses into JSON text and back. The JSON looks like this:
//!
//! ```text
//! [{"description": "lunch", "cents": 1250, "category": "food"}]
//! ```
//!
//! First add `use serde::{Deserialize, Serialize};`, then put `Serialize` and
//! `Deserialize` in the `derive` list of BOTH types. Note the lowercase
//! `"food"`: an attribute, `#[serde(rename_all = "lowercase")]`, does that.
//!
//! Python equivalent:
//!
//! ```text
//! def to_json(expenses):
//!     return json.dumps([asdict(e) for e in expenses])
//!
//! def from_json(text):
//!     expenses = [Expense(**d) for d in json.loads(text)]
//!     for e in expenses:
//!         if e.cents == 0:
//!             raise ZeroAmount(e.description)
//!     return expenses
//!
//! def append(text, expense):
//!     expenses = from_json(text) if text.strip() else []
//!     return to_json(expenses + [expense])
//! ```
//!
//! Run: `cargo test --offline -p capstone --test ex04`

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
    todo!()
}

/// Reads a JSON array. Bad JSON, a missing field or an unknown category is
/// `Json`. An amount of 0 is `ZeroAmount` with that expense's description.
pub fn from_json(text: &str) -> Result<Vec<Expense>, StorageError> {
    todo!()
}

/// Loads `json`, adds `expense` at the end and returns the new JSON.
/// Empty or blank `json` means "no expenses yet".
pub fn append(json: &str, expense: Expense) -> Result<String, StorageError> {
    todo!()
}
