//! Exercise 03: shared data with `Arc<Mutex<T>>`.
//!
//! Goal: let several threads change the same value. `Arc` lets many threads
//! own it. `Mutex` is a lock: only one thread at a time can get at the value.
//!
//! Python equivalent:
//!
//! ```text
//! lock = threading.Lock()
//!
//! def buy():                        # run by each customer's thread
//!     global stock
//!     with lock:                    # check AND take under the same lock
//!         if stock == 0:
//!             return False
//!         stock -= 1
//!         return True
//!
//! def guest_list(names):
//!     guests = []
//!     def arrive(name):
//!         with lock:
//!             guests.append(f"Welcome, {name}")
//!     ...one thread per name, join them all...
//!     return sorted(guests)
//! ```
//!
//! You will need: `use std::thread;`
//!
//! Run: `cargo test --offline -p concurrency --test ex03`

use std::sync::{Arc, Mutex};

/// Each customer is one thread that takes 1 ticket from `stock`, if any are
/// left. Return how many customers got a ticket.
pub fn sell_tickets(stock: Arc<Mutex<u32>>, customers: u32) -> u32 {
    todo!()
}

/// One thread per name adds "Welcome, NAME" to a shared list.
/// Threads finish in any order, so sort the list before returning it.
pub fn guest_list(names: Vec<String>) -> Vec<String> {
    todo!()
}
