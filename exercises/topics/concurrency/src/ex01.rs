//! Exercise 01: threads that borrow, with `std::thread::scope`.
//!
//! Goal: do two jobs at the same time on the same list. A "thread" is a second
//! line of execution inside your program. `thread::scope` waits for every
//! thread started inside it, so those threads may safely borrow your data.
//!
//! Python equivalent:
//!
//! ```text
//! def total_and_max(numbers):
//!     with ThreadPoolExecutor() as pool:   # waits at the end of the block
//!         total = pool.submit(sum, numbers)
//!         biggest = pool.submit(max, numbers, default=0)
//!         return total.result(), biggest.result()
//!
//! def sum_in_halves(numbers):
//!     mid = len(numbers) // 2
//!     with ThreadPoolExecutor() as pool:
//!         left = pool.submit(sum, numbers[:mid])
//!         right = pool.submit(sum, numbers[mid:])
//!         return left.result() + right.result()
//! ```
//!
//! You will need: `use std::thread;`
//!
//! Run: `cargo test --offline -p concurrency --test ex01`

/// The sum and the largest value (0 for an empty list).
/// Compute each one on its own thread.
pub fn total_and_max(numbers: &[u32]) -> (u32, u32) {
    todo!()
}

/// Split the list in two, sum each half on its own thread, add the results.
/// `numbers.split_at(mid)` gives you both halves.
pub fn sum_in_halves(numbers: &[u32]) -> u32 {
    todo!()
}
