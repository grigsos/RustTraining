//! Solution 05: break up one giant function.

use std::collections::BTreeMap;

/// One line of the log, borrowing the item name from the text.
#[derive(Debug, PartialEq)]
pub struct Sale<'a> {
    pub item: &'a str,
    pub quantity: u32,
}

/// Read one "item quantity" line.
pub fn parse_sale(line: &str) -> Option<Sale<'_>> {
    let mut words = line.split_whitespace();
    // Ask for three words and accept only "two, then nothing".
    // `let ... else` leaves early when the pattern does not match.
    let (Some(item), Some(number), None) = (words.next(), words.next(), words.next()) else {
        return None;
    };
    // `?` works on `Option` too. `.ok()` turns a `Result` into an `Option`.
    let quantity = number.parse().ok()?;
    Some(Sale { item, quantity })
}

/// Total quantity per item.
pub fn totals(log: &str) -> BTreeMap<&str, u32> {
    let mut result = BTreeMap::new();
    // `filter_map` drops the `None`s and unwraps the `Some`s.
    for sale in log.lines().filter_map(parse_sale) {
        // The entry API: insert 0 if the key is new, then add.
        *result.entry(sale.item).or_insert(0) += sale.quantity;
    }
    result
}

/// The best-selling item.
pub fn report(log: &str) -> String {
    let best = totals(log)
        .into_iter()
        // Keys arrive sorted, and only a strictly larger total replaces the
        // current best, so ties go to the alphabetically first item.
        .reduce(|best, next| if next.1 > best.1 { next } else { best });
    match best {
        Some((item, quantity)) => format!("best: {item} ({quantity})"),
        None => "no sales".to_string(),
    }
}
