//! Solution 03: `Option` instead of sentinel values.

/// Price of the first menu entry called `name`.
pub fn price_of(menu: &[(&str, u32)], name: &str) -> Option<u32> {
    // `find` gives `Option<&(..)>`; `map` changes the inside, if there is one.
    menu.iter()
        .find(|(item, _)| *item == name)
        .map(|&(_, price)| price)
}

/// Average price, rounded down.
pub fn average_price(menu: &[(&str, u32)]) -> Option<u32> {
    let sum: u32 = menu.iter().map(|&(_, price)| price).sum();
    // `checked_div` returns `None` instead of panicking when dividing by 0.
    sum.checked_div(menu.len() as u32)
}

/// One line of a receipt.
pub fn receipt_line(menu: &[(&str, u32)], name: &str) -> String {
    // There is no magic number to compare with: `match` names both cases.
    match price_of(menu, name) {
        Some(price) => format!("{name}: {price}"),
        None => format!("{name}: not sold"),
    }
}
