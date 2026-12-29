//! Solution 01: the data model.

use std::fmt;

/// What the money was spent on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Food,
    Travel,
    Rent,
    Other,
}

/// One thing you paid for. Money is kept in whole cents: floats cannot store
/// most decimal amounts exactly.
#[derive(Debug, Clone, PartialEq)]
pub struct Expense {
    pub description: String,
    pub cents: u32,
    pub category: Category,
}

impl Category {
    /// `true` for `Food` and `Rent`.
    pub fn is_essential(self) -> bool {
        // `matches!` is a `match` that answers yes or no.
        matches!(self, Category::Food | Category::Rent)
    }
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // No `_` arm: adding a variant later makes the compiler point here.
        let name = match self {
            Category::Food => "food",
            Category::Travel => "travel",
            Category::Rent => "rent",
            Category::Other => "other",
        };
        f.write_str(name)
    }
}

impl Expense {
    /// Builds an expense. The description is stored without surrounding spaces.
    pub fn new(description: &str, cents: u32, category: Category) -> Self {
        Self {
            // The struct needs to own its text, so copy the borrowed `&str`.
            description: description.trim().to_string(),
            cents,
            category,
        }
    }
}

impl fmt::Display for Expense {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `{:02}` pads with a zero, so 5 cents prints as `05`.
        write!(
            f,
            "{}.{:02} {}: {}",
            self.cents / 100,
            self.cents % 100,
            self.category,
            self.description
        )
    }
}
