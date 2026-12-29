//! Solution 05: `HashMap`.

use std::collections::HashMap;

/// Add `amount` of `item`.
pub fn add_stock(stock: &mut HashMap<String, u32>, item: &str, amount: u32) {
    // `or_insert` returns a mutable reference, so `*` reaches the number.
    *stock.entry(item.to_string()).or_insert(0) += amount;
}

/// How many of `item` there are.
pub fn quantity(stock: &HashMap<String, u32>, item: &str) -> u32 {
    // `get` may find nothing, so we must say what to use in that case.
    stock.get(item).copied().unwrap_or(0)
}

/// Items running out, sorted.
pub fn low_stock(stock: &HashMap<String, u32>, limit: u32) -> Vec<String> {
    let mut names = Vec::new();
    for (item, amount) in stock.iter() {
        if *amount < limit {
            // `clone` makes our own copy of the name.
            names.push(item.clone());
        }
    }
    // A HashMap has no fixed order (a dict does), so sort the result.
    names.sort();
    names
}

/// Words grouped by length.
pub fn group_by_length(words: &[&str]) -> HashMap<usize, Vec<String>> {
    let mut groups: HashMap<usize, Vec<String>> = HashMap::new();
    for word in words.iter() {
        // Like `setdefault(len(word), []).append(word)`; `or_default` inserts an empty Vec.
        groups.entry(word.len()).or_default().push(word.to_string());
    }
    groups
}
