//! Solution 02: `for` over ranges, and `while`.

/// Sum of the numbers from 1 to `limit` (inclusive) that divide evenly by `k`.
pub fn sum_multiples(limit: u32, k: u32) -> u32 {
    let mut total = 0;
    // `1..=limit` includes the end; `1..limit` would stop one short.
    for i in 1..=limit {
        if i % k == 0 {
            total += i;
        }
    }
    total // no semicolon: this is the return value
}

/// How many steps it takes to reach 1.
pub fn collatz_steps(n: u64) -> u32 {
    // Parameters are immutable, so make a mutable copy with the same name.
    let mut n = n;
    let mut steps = 0;
    while n != 1 {
        // `if` as a value again: it decides the next `n`.
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps
}
