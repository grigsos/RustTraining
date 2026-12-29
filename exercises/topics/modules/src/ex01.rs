//! Exercise 01: `mod` blocks, paths and `use`.
//!
//! Goal: fill in two nested modules, then call one from the other by its path.
//! The cube functions should reuse the square functions, not repeat the maths.
//!
//! Python equivalent (two files in a `geometry` package):
//!
//! ```text
//! # geometry/square.py
//! def area(side):      return side * side
//! def perimeter(side): return 4 * side
//!
//! # geometry/cube.py
//! from . import square
//! def surface_area(side): return 6 * square.area(side)
//! def volume(side):       return square.area(side) * side
//! ```
//!
//! Run: `cargo test --offline -p modules --test ex01`

pub mod geometry {
    pub mod square {
        pub fn area(side: u32) -> u32 {
            todo!()
        }

        pub fn perimeter(side: u32) -> u32 {
            todo!()
        }
    }

    pub mod cube {
        // Add a `use` line here. `super` means "the parent module" (`geometry`).

        pub fn surface_area(side: u32) -> u32 {
            todo!()
        }

        pub fn volume(side: u32) -> u32 {
            todo!()
        }
    }
}

/// For side 2, returns "square 4, cube 8" (area of the square, volume of the cube).
/// We are outside `geometry` here, so the paths start with `geometry::`.
pub fn describe(side: u32) -> String {
    todo!()
}
