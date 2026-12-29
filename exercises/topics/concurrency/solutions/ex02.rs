//! Solution 02: `thread::spawn`, `join` and `move`.

use std::thread::{self, JoinHandle};

/// Hand the list to a new thread.
pub fn spawn_total(numbers: Vec<u64>) -> JoinHandle<u64> {
    // `move` gives the closure ownership of `numbers`. Without it the thread
    // would only borrow a list that disappears when this function returns.
    thread::spawn(move || numbers.iter().sum())
}

/// One thread per word.
pub fn shout_all(words: Vec<String>) -> Vec<String> {
    // First start all the threads. `collect` matters: iterators are lazy, and
    // joining inside the same chain would run the threads one after another.
    let handles: Vec<JoinHandle<String>> = words
        .into_iter()
        .map(|word| thread::spawn(move || format!("{}!", word.to_uppercase())))
        .collect();

    // Then wait for them in the order they were started.
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}
