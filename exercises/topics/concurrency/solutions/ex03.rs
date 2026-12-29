//! Solution 03: shared data with `Arc<Mutex<T>>`.

use std::sync::{Arc, Mutex};
use std::thread;

/// One thread per customer, all sharing one stock.
pub fn sell_tickets(stock: Arc<Mutex<u32>>, customers: u32) -> u32 {
    let mut handles = Vec::new();
    for _ in 0..customers {
        // `Arc::clone` does not copy the number. It makes one more owner of
        // the same lock, and this owner moves into the thread.
        let stock = Arc::clone(&stock);
        handles.push(thread::spawn(move || {
            // Lock once, then check and change. Locking twice would let
            // another thread take the last ticket in between.
            let mut left = stock.lock().unwrap();
            if *left == 0 {
                false
            } else {
                *left -= 1; // `*` reaches the value behind the lock
                true
            }
        })); // `left` is dropped at the end of the closure: unlocked
    }

    let mut sold = 0;
    for handle in handles {
        if handle.join().unwrap() {
            sold += 1;
        }
    }
    sold
}

/// Every thread pushes into the same list.
pub fn guest_list(names: Vec<String>) -> Vec<String> {
    let guests = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();
    for name in names {
        let guests = Arc::clone(&guests);
        handles.push(thread::spawn(move || {
            guests.lock().unwrap().push(format!("Welcome, {name}"));
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }

    // Copy the list out from behind the lock, then sort our own copy.
    let mut result = guests.lock().unwrap().clone();
    result.sort();
    result
}
