//! Solution 01: closures and capturing.

/// Call `f` on `x`, then call `f` again on the result.
pub fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    // `impl Fn(i32) -> i32` accepts a closure or an ordinary function.
    f(f(x))
}

/// Return a closure that adds `n` to its argument.
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    // `move` puts a copy of `n` inside the closure. Without it the closure
    // would only borrow `n`, which disappears when this function returns.
    move |x| x + n
}

/// Return a closure that turns `"hi"` into `"[tag] hi"`.
pub fn make_tagger(tag: String) -> impl Fn(&str) -> String {
    // The closure now owns the `String`. `format!` only reads it, so the
    // closure is still `Fn` and can be called many times.
    move |text: &str| format!("[{tag}] {text}")
}

/// Call `action(0)`, `action(1)`, ... up to `action(times - 1)`.
pub fn repeat(times: u32, mut action: impl FnMut(u32)) {
    for i in 0..times {
        action(i);
    }
}
