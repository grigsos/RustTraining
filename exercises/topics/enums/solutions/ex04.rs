//! Solution 04: `Option<T>` and `if let`.

/// Price in cents, if the item is sold.
pub fn price_of(item: &str) -> Option<u32> {
    // A found value must be wrapped in `Some`.
    match item {
        "apple" => Some(40),
        "bread" => Some(250),
        "milk" => Some(120),
        _ => None,
    }
}

/// A line for the price list.
pub fn price_text(item: &str) -> String {
    // `if let` is a `match` with one interesting arm; `else` covers the rest.
    if let Some(cents) = price_of(item) {
        format!("{item}: {cents} cents")
    } else {
        format!("{item}: not sold")
    }
}

/// Total price of everything that is sold.
pub fn basket_total(items: &[&str]) -> u32 {
    let mut total = 0;
    for item in items {
        // `unwrap_or(0)` means "the value inside, or 0 when it is `None`".
        total += price_of(item).unwrap_or(0);
    }
    total
}
