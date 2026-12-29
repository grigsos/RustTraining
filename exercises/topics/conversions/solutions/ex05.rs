//! Solution 05: `FromStr`, `parse`, and `From` for errors.

use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
pub struct Order {
    pub item: String,
    pub quantity: u32,
}

#[derive(Debug, PartialEq)]
pub enum OrderError {
    MissingColon,
    EmptyItem,
    BadQuantity(ParseIntError),
}

/// Wrap a number-parsing error in `OrderError::BadQuantity`.
impl From<ParseIntError> for OrderError {
    fn from(e: ParseIntError) -> Self {
        OrderError::BadQuantity(e)
    }
}

/// Check in this order: the colon, then the item, then the quantity.
impl FromStr for Order {
    type Err = OrderError;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        // `let ... else` takes the `Some` apart or leaves the function.
        let Some((item, quantity)) = line.split_once(':') else {
            return Err(OrderError::MissingColon);
        };
        if item.is_empty() {
            return Err(OrderError::EmptyItem);
        }
        // The field type tells `parse` to produce a `u32`. On failure, `?`
        // calls `OrderError::from` on the `ParseIntError`.
        Ok(Order {
            item: item.to_string(),
            quantity: quantity.parse()?,
        })
    }
}

/// Add up the quantities of all the lines. Stop at the first bad line and
/// return its error.
pub fn total_quantity(lines: &[&str]) -> Result<u32, OrderError> {
    let mut total = 0;
    for line in lines {
        // `parse` uses our `FromStr` impl. `::<Order>` picks the target type.
        let order = line.parse::<Order>()?;
        total += order.quantity;
    }
    Ok(total)
}
