//! Exercise 03: structs and `impl` blocks.
//!
//! Goal: fill in the methods of a `Rectangle`. A `struct` holds the data, an
//! `impl` block holds the functions. `&self` reads the value, `&mut self` is
//! allowed to change it. `Self` means "this type".
//!
//! `#[derive(Debug, PartialEq)]` asks the compiler to write the code for
//! printing with `{:?}` and comparing with `==`.
//!
//! Python equivalent:
//!
//! ```text
//! @dataclass
//! class Rectangle:
//!     width: int
//!     height: int
//!
//!     @classmethod
//!     def square(cls, side):
//!         return cls(side, side)
//!
//!     def area(self):
//!         return self.width * self.height
//!
//!     def can_hold(self, other):
//!         return self.width >= other.width and self.height >= other.height
//!
//!     def scale(self, factor):
//!         self.width *= factor
//!         self.height *= factor
//! ```
//!
//! Run: `cargo test --offline -p collections --test ex03`

#[derive(Debug, PartialEq)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    /// A rectangle with both sides equal to `side`. Called as
    /// `Rectangle::square(3)`.
    pub fn square(side: u32) -> Self {
        todo!()
    }

    /// Width times height.
    pub fn area(&self) -> u32 {
        todo!()
    }

    /// True when `other` fits inside without rotating. Equal sides fit.
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        todo!()
    }

    /// Multiply both sides by `factor`, changing this rectangle.
    pub fn scale(&mut self, factor: u32) {
        todo!()
    }
}
