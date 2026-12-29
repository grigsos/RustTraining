//! Exercise 02: enum variants that carry data.
//!
//! Goal: each delivery option holds different information. A `match` arm both
//! picks the variant and gives names to the data inside it.
//!
//! `&Delivery` means the function only looks at the value (more in the
//! ownership topic).
//!
//! Python equivalent (3.10+):
//!
//! ```text
//! @dataclass
//! class Pickup: pass
//! @dataclass
//! class Locker:
//!     number: int
//! @dataclass
//! class Home:
//!     street: str
//!     floor: int
//!
//! def fee(delivery):
//!     match delivery:
//!         case Pickup():
//!             return 0
//!         case Locker():
//!             return 2
//!         case Home(floor=floor):
//!             return 5 + floor
//!
//! def label(delivery):
//!     match delivery:
//!         case Pickup():
//!             return "pickup"
//!         case Locker(number):
//!             return f"locker {number}"
//!         case Home(street, floor):
//!             return f"{street}, floor {floor}"
//! ```
//!
//! Run: `cargo test --offline -p enums --test ex02`

pub enum Delivery {
    Pickup,
    Locker(u32),
    Home { street: String, floor: u32 },
}

/// Pickup: 0. Locker: 2. Home: 5, plus 1 for every floor.
pub fn fee(delivery: &Delivery) -> u32 {
    todo!()
}

/// "pickup", "locker 7" or "Main Street, floor 3".
pub fn label(delivery: &Delivery) -> String {
    todo!()
}
