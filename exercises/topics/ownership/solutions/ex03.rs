//! Solution 03: mutable borrows with `&mut`.

/// `&mut [u32]` is a mutable view of a list. Looping over it gives `&mut u32` items.
pub fn add_bonus(scores: &mut [u32], bonus: u32) {
    for score in scores {
        *score += bonus; // `*` reaches the number behind the reference
    }
}

/// Fix for E0502: clone first, so no borrow is left when `push` runs.
pub fn add_then_repeat_first(names: &mut Vec<String>, newcomer: String) {
    let first = names[0].clone(); // an owned String, not a reference
    names.push(newcomer);
    names.push(first);
}

/// Fix for E0499: use one short borrow at a time.
pub fn move_points(scores: &mut [u32], amount: u32) {
    scores[0] -= amount; // this borrow ends at the semicolon
    scores[1] += amount;
}
