//! Solution 02: `let`, `mut` and shadowing.

/// Total in euros: a coffee costs 3, a cake costs 4.
pub fn bill(coffees: u32, cakes: u32) -> u32 {
    // `mut` says: this variable is going to change.
    let mut total = 0;
    total += coffees * 3;
    total += cakes * 4;
    total
}

/// Add the bonus to the points, then double the result.
pub fn final_score(points: i32, bonus: i32) -> i32 {
    // Each `let` makes a new variable that hides (shadows) the previous one.
    // None of them needs `mut`.
    let score = points;
    let score = score + bonus;
    // The last line needs no new name: it is the result.
    score * 2
}

/// Swap the two values, then report them as `a=2, b=1`.
pub fn swapped(a: i32, b: i32) -> String {
    // The right side is built first, then unpacked, as in Python.
    let (a, b) = (b, a);
    format!("a={a}, b={b}")
}
