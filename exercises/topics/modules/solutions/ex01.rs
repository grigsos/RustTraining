//! Solution 01: `mod` blocks, paths and `use`.

pub mod geometry {
    pub mod square {
        pub fn area(side: u32) -> u32 {
            side * side
        }

        pub fn perimeter(side: u32) -> u32 {
            4 * side
        }
    }

    pub mod cube {
        // Like `from . import square`: bring the sibling module into scope,
        // then call `square::area`. Importing the module, not the function,
        // keeps it clear at the call site where `area` comes from.
        use super::square;

        pub fn surface_area(side: u32) -> u32 {
            6 * square::area(side)
        }

        pub fn volume(side: u32) -> u32 {
            square::area(side) * side
        }
    }
}

/// A full path works without any `use`.
pub fn describe(side: u32) -> String {
    // Every step on the path, `square` and `area`, has to be `pub`.
    format!(
        "square {}, cube {}",
        geometry::square::area(side),
        geometry::cube::volume(side)
    )
}
