//! Exercise 01: a simple enum and an exhaustive `match`.
//!
//! Goal: model a traffic light. An enum lists every value a type can have, and
//! `match` must handle all of them. Try leaving one arm out and read the error.
//!
//! Python equivalent:
//!
//! ```text
//! class Light(Enum):
//!     RED = auto()
//!     YELLOW = auto()
//!     GREEN = auto()
//!
//! def next_light(light):
//!     match light:
//!         case Light.RED:
//!             return Light.GREEN
//!         case Light.GREEN:
//!             return Light.YELLOW
//!         case Light.YELLOW:
//!             return Light.RED
//!
//! def seconds(light):
//!     return {Light.RED: 30, Light.YELLOW: 5, Light.GREEN: 25}[light]
//! ```
//!
//! Run: `cargo test --offline -p enums --test ex01`

// `derive` lets the tests copy, compare (`==`) and print a `Light`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Light {
    Red,
    Yellow,
    Green,
}

/// Red becomes Green, Green becomes Yellow, Yellow becomes Red.
pub fn next_light(light: Light) -> Light {
    todo!()
}

/// How long the light stays on: Red 30, Yellow 5, Green 25.
pub fn seconds(light: Light) -> u32 {
    todo!()
}
