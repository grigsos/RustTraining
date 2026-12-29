//! Solution 02: `Display` and `to_string`.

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
        // `write!` is `format!` that writes into `f`. `:02` pads with a zero.
        // No semicolon: its `fmt::Result` is what `fmt` returns.
        write!(f, "{}:{:02}", self.0 / 60, self.0 % 60)
    }
}

/// The title, then the time in brackets: `Intro (3:07)`.
impl fmt::Display for Track {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `{}` on `self.time` calls the `Display` impl above.
        write!(f, "{} ({})", self.title, self.time)
    }
}

/// A line of a playlist: `1. Intro (3:07)`.
pub fn numbered(position: usize, track: &Track) -> String {
    // `format!` uses `Display` too, so there is nothing to convert by hand.
    format!("{position}. {track}")
}
