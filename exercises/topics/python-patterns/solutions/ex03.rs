//! Solution 03: a map of typed structs.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub quantity: u32,
    pub price_cents: u32,
}

/// Product name to item.
pub type Stock = HashMap<String, Item>;

/// Add or replace an item.
pub fn add_item(stock: &mut Stock, name: &str, quantity: u32, price_cents: u32) {
    let item = Item {
        quantity,
        price_cents,
    };
    stock.insert(name.to_string(), item);
}

/// The value of everything in stock.
pub fn total_value(stock: &Stock) -> u32 {
    stock.values().map(|i| i.quantity * i.price_cents).sum()
}

/// Sell some of one item.
pub fn sell(stock: &mut Stock, name: &str, amount: u32) -> Result<u32, String> {
    // `get_mut` gives `None` for a missing key; `ok_or_else` makes that an error.
    let item = stock
        .get_mut(name)
        .ok_or_else(|| format!("unknown item: {name}"))?;
    // Check first: subtracting below zero on a `u32` would panic.
    if amount > item.quantity {
        return Err(format!("not enough {name}"));
    }
    item.quantity -= amount;
    Ok(amount * item.price_cents)
}

/// Sorted names of items that ran out.
pub fn sold_out(stock: &Stock) -> Vec<String> {
    let mut names: Vec<String> = stock
        .iter()
        .filter(|(_, item)| item.quantity == 0)
        .map(|(name, _)| name.clone())
        .collect();
    // A `HashMap` has no order, unlike a Python dict.
    names.sort();
    names
}
