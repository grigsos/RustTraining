//! Exercise 02: `Display` and `to_string`.
//!
//! Goal: teach your own types how to print. Implement `Display` and you can
//! use `{}` in `format!`, and you also get `.to_string()` for free.
//!
//! Python equivalent:
//!
//! ```text
//! class TrackTime:
//!     def __init__(self, seconds):
//!         self.seconds = seconds
//!
//!     def __str__(self):
//!         return f"{self.seconds // 60}:{self.seconds % 60:02}"
//!
//! class Track:
//!     def __init__(self, title, time):
//!         self.title, self.time = title, time
//!
//!     def __str__(self):
//!         return f"{self.title} ({self.time})"
//!
//! def numbered(position, track):
//!     return f"{position}. {track}"
//! ```
//!
//! Run: `cargo test --offline -p conversions --test ex02`

use std::fmt;

/// A length in whole seconds.
pub struct TrackTime(pub u32);

pub struct Track {
    pub title: String,
    pub time: TrackTime,
}

/// Minutes, a colon, then two-digit seconds: `3:07`.
impl fmt::Display for TrackTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// The title, then the time in brackets: `Intro (3:07)`.
impl fmt::Display for Track {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// A line of a playlist: `1. Intro (3:07)`.
pub fn numbered(position: usize, track: &Track) -> String {
    todo!()
}
