//! Solution 01: threads that borrow, with `std::thread::scope`.

use std::thread;

/// The sum and the largest value, one thread each.
pub fn total_and_max(numbers: &[u32]) -> (u32, u32) {
    // `s.spawn` starts a thread. It may borrow `numbers`, because the scope
    // does not end before the thread does.
    thread::scope(|s| {
        let total = s.spawn(|| numbers.iter().sum::<u32>());
        let biggest = s.spawn(|| numbers.iter().copied().max().unwrap_or(0));
        // `join` waits for a thread and hands back its result. It is a
        // `Result`, which is an `Err` only if that thread panicked.
        (total.join().unwrap(), biggest.join().unwrap())
    })
}

/// Sum both halves at the same time.
pub fn sum_in_halves(numbers: &[u32]) -> u32 {
    let (left, right) = numbers.split_at(numbers.len() / 2);
    thread::scope(|s| {
        let first = s.spawn(|| left.iter().sum::<u32>());
        let second = s.spawn(|| right.iter().sum::<u32>());
        first.join().unwrap() + second.join().unwrap()
    })
}
