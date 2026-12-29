//! Exercise 02: `thread::spawn`, `join` and `move`.
//!
//! Goal: start threads that are free to outlive the function that made them.
//! Such a thread may not borrow local variables, so you `move` the data into
//! it. `spawn` gives back a `JoinHandle`: call `join` on it to get the result.
//!
//! Python equivalent:
//!
//! ```text
//! def spawn_total(numbers):
//!     return pool.submit(sum, numbers)      # a future: ask it for .result()
//!
//! def shout_all(words):
//!     futures = [pool.submit(lambda w=w: w.upper() + "!") for w in words]
//!     return [f.result() for f in futures]
//! ```
//!
//! You will need: `use std::thread;`
//!
//! Run: `cargo test --offline -p concurrency --test ex02`

use std::thread::JoinHandle;

/// Start a thread that sums `numbers`, and return its handle without waiting.
pub fn spawn_total(numbers: Vec<u64>) -> JoinHandle<u64> {
    todo!()
}

/// Upper-case each word and add "!", using one thread per word.
/// The results must be in the same order as the input.
pub fn shout_all(words: Vec<String>) -> Vec<String> {
    todo!()
}
