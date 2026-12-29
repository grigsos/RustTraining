//! Solution 03: `Display` and `derive`.

use std::fmt;

// Field order matters: `major` is compared first, then `minor`.
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `write!` is like `format!`, but it writes into `f`.
        // No semicolon: its result is what the function returns.
        write!(f, "v{}.{}", self.major, self.minor)
    }
}

/// An owned copy of the newer of the two versions.
pub fn newest(a: &Version, b: &Version) -> Version {
    // `>` comes from `PartialOrd`, `.clone()` from `Clone`.
    if a > b { a.clone() } else { b.clone() }
}

/// What to tell the user.
pub fn upgrade_message(old: &Version, new: &Version) -> String {
    // `==` comes from `PartialEq`, and `{old}` uses our `Display`.
    if old == new {
        format!("{old} is up to date")
    } else {
        format!("{old} -> {new}")
    }
}
