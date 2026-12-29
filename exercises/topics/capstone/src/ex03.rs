//! Stage 03: summaries with iterators and `HashMap`.
//!
//! Goal: answer questions about a list of expenses without changing or copying
//! it. The functions borrow a slice, `&[Expense]`.
//!
//! Python equivalent:
//!
//! ```text
//! def total(es):              return sum(e.cents for e in es)
//! def total_by_category(es):
//!     totals = defaultdict(int)
//!     for e in es:
//!         totals[e.category] += e.cents
//!     return totals
//! def largest(es):            return max(es, key=lambda e: e.cents, default=None)
//! def descriptions_in(es, c): return [e.description for e in es if e.category == c]
//! def ranked(es):
//!     return sorted(total_by_category(es).items(), key=lambda p: (-p[1], p[0]))
//! ```
//!
//! Run: `cargo test --offline -p capstone --test ex03`

use std::collections::HashMap;

/// What the money was spent on. `Hash` lets it be a `HashMap` key, and `Ord`
/// orders the variants as written: Food < Travel < Rent < Other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

/// The sum of all amounts, in cents.
pub fn total(expenses: &[Expense]) -> u32 {
    todo!()
}

/// Cents spent per category. Categories with no expenses are left out.
pub fn total_by_category(expenses: &[Expense]) -> HashMap<Category, u32> {
    todo!()
}

/// The most expensive entry, or `None` for an empty list. When two are equally
/// large, either one is fine.
pub fn largest(expenses: &[Expense]) -> Option<&Expense> {
    todo!()
}

/// The descriptions in one category, in list order, borrowed from the list.
pub fn descriptions_in(expenses: &[Expense], category: Category) -> Vec<&str> {
    todo!()
}

/// `(category, cents)` pairs, biggest total first. Equal totals are ordered by
/// category.
pub fn ranked(expenses: &[Expense]) -> Vec<(Category, u32)> {
    todo!()
}
