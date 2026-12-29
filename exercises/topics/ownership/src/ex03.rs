//! Exercise 03: mutable borrows with `&mut`.
//!
//! Goal: change the caller's data in place, and fix the two classic borrow errors.
//!
//! Python equivalent:
//!
//! ```text
//! def add_bonus(scores, bonus):
//!     for i in range(len(scores)):
//!         scores[i] += bonus
//!
//! def add_then_repeat_first(names, newcomer):
//!     first = names[0]            # assume names is not empty
//!     names.append(newcomer)
//!     names.append(first)
//!
//! def move_points(scores, amount):
//!     scores[0] -= amount
//!     scores[1] += amount
//! ```
//!
//! `&mut [u32]` lets you change the items of a list, but not add or remove any.
//! Pass `&mut my_vec`.
//!
//! Two tempting versions that do NOT compile. Write fixed ones below.
//!
//! ```text
//! // E0502: `first` points into the list, and is used after `push` changed it.
//! let first = &names[0];
//! names.push(newcomer);
//! names.push(first.clone());
//!
//! // E0499: two `&mut` into the same list at the same time.
//! let a = &mut scores[0];
//! let b = &mut scores[1];
//! *a -= amount;
//! *b += amount;
//! ```
//!
//! Run: `cargo test --offline -p ownership --test ex03`

/// Adds `bonus` to every score, in place.
pub fn add_bonus(scores: &mut [u32], bonus: u32) {
    todo!()
}

/// Appends `newcomer`, then a copy of the first name. The list is never empty.
pub fn add_then_repeat_first(names: &mut Vec<String>, newcomer: String) {
    todo!()
}

/// Moves `amount` points from `scores[0]` to `scores[1]`.
/// There are at least two scores, and `scores[0] >= amount`.
pub fn move_points(scores: &mut [u32], amount: u32) {
    todo!()
}
