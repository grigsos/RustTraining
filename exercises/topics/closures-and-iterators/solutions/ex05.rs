//! Solution 05: a custom iterator.

/// Yields `n`, then `n / 2`, then half of that, and so on down to 1.
pub struct Halvings {
    /// The value to hand out next. 0 means finished.
    pub current: u32,
}

impl Halvings {
    pub fn new(n: u32) -> Self {
        Halvings { current: n }
    }
}

impl Iterator for Halvings {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.current == 0 {
            return None; // Python: the generator ends (StopIteration)
        }
        // Save the value, move the state on, then hand the saved value out.
        let value = self.current;
        self.current /= 2;
        Some(value)
    }
}

/// How many values `Halvings` produces for `n`.
pub fn halving_count(n: u32) -> usize {
    Halvings::new(n).count()
}

/// The odd values among the halvings of `n`, in order.
pub fn odd_halvings(n: u32) -> Vec<u32> {
    // `Halvings` is an iterator, so no `.iter()` is needed.
    Halvings::new(n).filter(|x| x % 2 == 1).collect()
}
