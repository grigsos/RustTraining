//! Solution 03: match guards and `matches!`.

#[derive(Debug, Clone, Copy)]
pub enum Reading {
    Temperature(i32),
    Humidity(u32),
    Offline,
}

/// A one-word summary of the reading.
pub fn status(reading: Reading) -> &'static str {
    // A guarded arm only matches when its condition is true; otherwise the
    // next arm is tried. So each variant ends with an arm without a guard.
    match reading {
        Reading::Temperature(c) if c < 0 => "freezing",
        Reading::Temperature(c) if c > 30 => "hot",
        Reading::Temperature(_) => "ok",
        Reading::Humidity(p) if p > 70 => "damp",
        Reading::Humidity(_) => "ok",
        Reading::Offline => "no signal",
    }
}

/// Whether someone should look at this sensor.
pub fn needs_attention(reading: Reading) -> bool {
    // `matches!` takes a value and a pattern. The pattern may use `|` and a
    // guard, just like a `match` arm. Anything else gives `false`.
    matches!(reading, Reading::Offline)
        || matches!(reading, Reading::Temperature(c) if !(0..=30).contains(&c))
}
