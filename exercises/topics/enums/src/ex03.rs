//! Exercise 03: match guards and `matches!`.
//!
//! Goal: react to sensor readings. A guard (`if ...` after a pattern) adds a
//! condition to an arm. `matches!` answers "does this fit the pattern?" with a
//! `bool`.
//!
//! Python equivalent (3.10+):
//!
//! ```text
//! def status(reading):
//!     match reading:
//!         case Temperature(c) if c < 0:
//!             return "freezing"
//!         case Temperature(c) if c > 30:
//!             return "hot"
//!         case Temperature():
//!             return "ok"
//!         case Humidity(p) if p > 70:
//!             return "damp"
//!         case Humidity():
//!             return "ok"
//!         case Offline():
//!             return "no signal"
//!
//! def needs_attention(reading):
//!     match reading:
//!         case Offline():
//!             return True
//!         case Temperature(c):
//!             return c < 0 or c > 30
//!         case _:
//!             return False
//! ```
//!
//! Run: `cargo test --offline -p enums --test ex03`

#[derive(Debug, Clone, Copy)]
pub enum Reading {
    Temperature(i32),
    Humidity(u32),
    Offline,
}

/// Temperature: below 0 "freezing", above 30 "hot", else "ok".
/// Humidity: above 70 "damp", else "ok". Offline: "no signal".
pub fn status(reading: Reading) -> &'static str {
    todo!()
}

/// True when the sensor is offline, or the temperature is below 0 or above 30.
/// Humidity never counts. Use `matches!`.
pub fn needs_attention(reading: Reading) -> bool {
    todo!()
}
