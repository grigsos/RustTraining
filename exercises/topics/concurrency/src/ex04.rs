//! Exercise 04: channels (`std::sync::mpsc`).
//!
//! Goal: instead of sharing a value, let threads send messages. A channel has
//! two ends: a `Sender` puts values in, a `Receiver` takes them out. "mpsc"
//! means many senders, one receiver. Sending moves the value to the other side.
//!
//! Python equivalent (a `queue.Queue`):
//!
//! ```text
//! def send_squares(numbers, q):
//!     for n in numbers:
//!         q.put(n * n)
//!     q.put(None)                   # "I am done"
//!
//! def collect_all(q):
//!     return list(iter(q.get, None))
//!
//! def worker_reports(workers):
//!     q = queue.Queue()
//!     threads = [threading.Thread(target=lambda i=i: q.put(f"worker {i} done"))
//!                for i in range(1, workers + 1)]
//!     ...start them all, join them all...
//!     return sorted(q.get() for _ in range(workers))
//! ```
//!
//! Rust needs no `None` marker: the channel closes by itself once every
//! `Sender` has been dropped (thrown away).
//!
//! You will need: `use std::sync::mpsc;` and `use std::thread;`
//! If a test never finishes, a `Sender` is still alive. Stop it with Ctrl+C.
//!
//! Run: `cargo test --offline -p concurrency --test ex04`

use std::sync::mpsc::{Receiver, Sender};

/// Send the square of each number, in order.
pub fn send_squares(numbers: Vec<u32>, tx: Sender<u32>) {
    todo!()
}

/// Receive until the channel closes, and return everything received.
pub fn collect_all(rx: Receiver<u32>) -> Vec<u32> {
    todo!()
}

/// Start threads numbered 1 to `workers`. Each sends "worker N done" through
/// its own clone of the sender. Return all the messages, sorted.
pub fn worker_reports(workers: u32) -> Vec<String> {
    todo!()
}
