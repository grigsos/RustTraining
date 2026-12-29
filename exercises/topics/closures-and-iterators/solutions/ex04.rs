//! Solution 04: `enumerate` and `zip`.

/// Number the lines from 1.
pub fn numbered(lines: &[&str]) -> Vec<String> {
    // `enumerate` has no `start` argument: it counts from 0, so add 1.
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| format!("{}. {line}", i + 1))
        .collect()
}

/// Sum of price times quantity, pair by pair.
pub fn order_total(prices: &[u32], quantities: &[u32]) -> u32 {
    // The closure unpacks each pair in its argument list, like
    // `for p, q in zip(...)`.
    prices.iter().zip(quantities).map(|(p, q)| p * q).sum()
}

/// Every position (from 0) where `wanted` appears.
pub fn positions_of(items: &[&str], wanted: &str) -> Vec<usize> {
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| **item == wanted) // `item` is a `&&&str` here
        .map(|(i, _)| i)
        .collect()
}

/// How many values are larger than the one just before them.
pub fn count_rises(values: &[i32]) -> usize {
    // Zipping a list with itself shifted by one gives neighbouring pairs.
    values
        .iter()
        .zip(values.iter().skip(1))
        .filter(|(a, b)| b > a)
        .count()
}
