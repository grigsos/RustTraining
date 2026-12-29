//! Solution 03: structs and `impl` blocks.

#[derive(Debug, PartialEq)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    /// No `self`: this is an "associated function", often used as a constructor.
    pub fn square(side: u32) -> Self {
        Self {
            width: side,
            height: side,
        }
    }

    /// Width times height.
    pub fn area(&self) -> u32 {
        self.width * self.height
    }

    /// True when `other` fits inside.
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        self.width >= other.width && self.height >= other.height
    }

    /// `&mut self` is needed because the fields change.
    pub fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }
}
