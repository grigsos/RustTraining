//! Solution 05: `thiserror`.

use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum OrderError {
    #[error("no ':' in '{0}'")]
    MissingColon(String),
    #[error("unknown item: {0}")]
    UnknownItem(String),
    // `#[from]` writes the conversion that `?` uses below.
    #[error("bad quantity: {0}")]
    BadQuantity(#[from] ParseIntError),
    #[error("quantity is zero")]
    ZeroQuantity,
}

/// The cost of one "name:quantity" line.
pub fn line_cost(line: &str) -> Result<u32, OrderError> {
    let (name, quantity_text) = line
        .split_once(':')
        .ok_or(OrderError::MissingColon(line.to_string()))?;
    let price = match name {
        "apple" => 30,
        "bread" => 250,
        "milk" => 120,
        // An arm may leave the function instead of producing a number.
        _ => return Err(OrderError::UnknownItem(name.to_string())),
    };
    // No `map_err`: `?` turns `ParseIntError` into `OrderError::BadQuantity`.
    let quantity: u32 = quantity_text.parse()?;
    if quantity == 0 {
        return Err(OrderError::ZeroQuantity);
    }
    Ok(price * quantity)
}

/// The total of a whole order.
pub fn order_total(lines: &[&str]) -> Result<u32, OrderError> {
    let mut total = 0;
    for line in lines {
        total += line_cost(line)?;
    }
    Ok(total)
}
