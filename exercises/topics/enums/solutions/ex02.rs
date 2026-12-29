//! Solution 02: enum variants that carry data.

pub enum Delivery {
    Pickup,
    Locker(u32),
    Home { street: String, floor: u32 },
}

/// The price of a delivery.
pub fn fee(delivery: &Delivery) -> u32 {
    match delivery {
        Delivery::Pickup => 0,
        // `_` ignores the locker number: we do not need it here.
        Delivery::Locker(_) => 2,
        // `..` ignores the other named fields. Because we matched on a
        // reference, `floor` is a reference too; `+` accepts that.
        Delivery::Home { floor, .. } => 5 + floor,
    }
}

/// A short text describing the delivery.
pub fn label(delivery: &Delivery) -> String {
    match delivery {
        // `to_string` turns fixed text into an owned `String`.
        Delivery::Pickup => "pickup".to_string(),
        Delivery::Locker(number) => format!("locker {number}"),
        Delivery::Home { street, floor } => format!("{street}, floor {floor}"),
    }
}
