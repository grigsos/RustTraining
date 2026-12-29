//! Exercise 02: `for` over ranges, and `while`.
//!
//! Goal: add up multiples with a `for` loop, then count Collatz steps with a
//! `while` loop.
//!
//! Python equivalent:
//!
//! ```text
//! def sum_multiples(limit, k):
//!     total = 0
//!     for i in range(1, limit + 1):
//!         if i % k == 0:
//!             total += i
//!     return total
//!
//! def collatz_steps(n):
//!     steps = 0
//!     while n != 1:
//!         n = n // 2 if n % 2 == 0 else 3 * n + 1
//!         steps += 1
//!     return steps
//! ```
//!
//! Run: `cargo test --offline -p control-flow --test ex02`

/// Sum of the numbers from 1 to `limit` (inclusive) that divide evenly by `k`.
/// `k` is never 0.
pub fn sum_multiples(limit: u32, k: u32) -> u32 {
    todo!()
}

/// How many steps it takes to reach 1: halve even numbers, and turn odd
/// numbers into `3 * n + 1`. `n` is at least 1.
pub fn collatz_steps(n: u64) -> u32 {
    todo!()
}
