//! Stage 01: the data model.
//!
//! Goal: describe an expense with a struct and an enum, and teach both how to
//! print themselves by implementing `Display` (Python's `__str__`).
//!
//! Python equivalent:
//!
//! ```text
//! class Category(Enum):
//!     FOOD = "food"      # also "travel", "rent", "other"
//!     def __str__(self): return self.value
//!     def is_essential(self): return self in (Category.FOOD, Category.RENT)
//!
//! @dataclass
//! class Expense:
//!     description: str
//!     cents: int
//!     category: Category
//!     def __str__(self):
//!         return f"{self.cents // 100}.{self.cents % 100:02} {self.category}: {self.description}"
//! ```
//!
//! Run: `cargo test --offline -p capstone --test ex01`

use std::fmt;

/// What the money was spent on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Food,
    Travel,
    Rent,
    Other,
}

/// One thing you paid for. Money is kept in whole cents: floats cannot store
/// most decimal amounts exactly.
#[derive(Debug, Clone, PartialEq)]
pub struct Expense {
    pub description: String,
    pub cents: u32,
    pub category: Category,
}

impl Category {
    /// `true` for `Food` and `Rent`.
    pub fn is_essential(self) -> bool {
        todo!()
    }
}

impl fmt::Display for Category {
    /// The lowercase name: `food`, `travel`, `rent` or `other`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl Expense {
    /// Builds an expense. The description is stored without surrounding spaces.
    pub fn new(description: &str, cents: u32, category: Category) -> Self {
        todo!()
    }
}

impl fmt::Display for Expense {
    /// For example `12.50 food: lunch`. Always two digits after the point.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}
