//! Solution 03: summaries with iterators and `HashMap`.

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
    expenses.iter().map(|e| e.cents).sum()
}

/// Cents spent per category.
pub fn total_by_category(expenses: &[Expense]) -> HashMap<Category, u32> {
    let mut totals = HashMap::new();
    for e in expenses {
        // `entry` is Rust's `defaultdict`: insert 0 if missing, then add.
        *totals.entry(e.category).or_insert(0) += e.cents;
    }
    totals
}

/// The most expensive entry.
pub fn largest(expenses: &[Expense]) -> Option<&Expense> {
    // `max_by_key` already returns `None` for an empty iterator.
    expenses.iter().max_by_key(|e| e.cents)
}

/// The descriptions in one category.
pub fn descriptions_in(expenses: &[Expense], category: Category) -> Vec<&str> {
    expenses
        .iter()
        .filter(|e| e.category == category)
        // `as_str` borrows the text: nothing is copied.
        .map(|e| e.description.as_str())
        .collect()
}

/// Totals sorted from biggest to smallest.
pub fn ranked(expenses: &[Expense]) -> Vec<(Category, u32)> {
    let mut pairs: Vec<_> = total_by_category(expenses).into_iter().collect();
    // A `HashMap` has no fixed order, so sort. Comparing `b` with `a` puts big
    // totals first; `then` breaks ties by category.
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    pairs
}
