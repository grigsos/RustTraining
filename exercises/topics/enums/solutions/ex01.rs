//! Solution 01: a simple enum and an exhaustive `match`.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Light {
    Red,
    Yellow,
    Green,
}

/// The light that follows `light`.
pub fn next_light(light: Light) -> Light {
    // No `_` arm on purpose: if someone adds a variant later, the compiler
    // points at this `match` until it is handled.
    match light {
        Light::Red => Light::Green,
        Light::Green => Light::Yellow,
        Light::Yellow => Light::Red,
    }
}

/// How long the light stays on.
pub fn seconds(light: Light) -> u32 {
    // Variants are written with their enum's name: `Light::Red`.
    match light {
        Light::Red => 30,
        Light::Yellow => 5,
        Light::Green => 25,
    }
}
