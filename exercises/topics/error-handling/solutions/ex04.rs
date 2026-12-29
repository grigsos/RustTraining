//! Solution 04: your own error enum.

/// Everything that can go wrong at the vending machine.
#[derive(Debug, PartialEq)]
pub enum VendError {
    UnknownItem(String),
    BadAmount(String),
    NotEnoughMoney { missing: u32 },
}

/// The price in cents, if we sell it.
pub fn price_of(item: &str) -> Option<u32> {
    // "Not found" has only one meaning here, so `Option` is enough.
    match item {
        "cola" => Some(150),
        "crisps" => Some(100),
        "chocolate" => Some(120),
        _ => None,
    }
}

/// The change left after buying `item`.
pub fn buy(item: &str, paid_text: &str) -> Result<u32, VendError> {
    // The caller knows what "None" means, and says so with `ok_or`.
    let price = price_of(item).ok_or(VendError::UnknownItem(item.to_string()))?;
    let paid: u32 = paid_text
        .parse()
        .map_err(|_| VendError::BadAmount(paid_text.to_string()))?;
    if paid < price {
        return Err(VendError::NotEnoughMoney {
            missing: price - paid,
        });
    }
    Ok(paid - price)
}

/// The customer-facing text for each error.
pub fn explain(error: &VendError) -> String {
    // No `_` arm: a new variant will not compile until it gets a message.
    match error {
        VendError::UnknownItem(name) => format!("we do not sell {name}"),
        VendError::BadAmount(text) => format!("'{text}' is not an amount"),
        VendError::NotEnoughMoney { missing } => format!("insert {missing} more cents"),
    }
}
