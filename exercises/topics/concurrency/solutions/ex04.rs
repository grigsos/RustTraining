//! Solution 04: channels (`std::sync::mpsc`).

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

/// The sender is owned by this function.
pub fn send_squares(numbers: Vec<u32>, tx: Sender<u32>) {
    for n in numbers {
        // `send` fails only if the receiver is gone.
        tx.send(n * n).unwrap();
    }
} // `tx` is dropped here, which tells the receiver there is no more to come

/// Drain the channel.
pub fn collect_all(rx: Receiver<u32>) -> Vec<u32> {
    // Iterating a receiver waits for each message and stops when the channel
    // is closed.
    rx.iter().collect()
}

/// Many senders, one receiver.
pub fn worker_reports(workers: u32) -> Vec<String> {
    let (tx, rx) = mpsc::channel();
    for id in 1..=workers {
        let tx = tx.clone();
        // No `join` needed: receiving until the channel closes already waits
        // for every thread to finish sending.
        thread::spawn(move || tx.send(format!("worker {id} done")).unwrap());
    }
    // Drop the original sender, or the channel never closes and we wait forever.
    drop(tx);

    let mut reports: Vec<String> = rx.iter().collect();
    reports.sort();
    reports
}
