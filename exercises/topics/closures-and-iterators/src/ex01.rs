//! Exercise 01: closures and capturing.
//!
//! Goal: pass closures into functions, and return them. A closure is written
//! `|args| body` and may use variables from around it.
//!
//! Python equivalent:
//!
//! ```text
//! def apply_twice(f, x):
//!     return f(f(x))
//!
//! def make_adder(n):
//!     return lambda x: x + n
//!
//! def make_tagger(tag):
//!     return lambda text: f"[{tag}] {text}"
//!
//! def repeat(times, action):
//!     for i in range(times):
//!         action(i)
//! ```
//!
//! Run: `cargo test --offline -p closures-and-iterators --test ex01`

/// Call `f` on `x`, then call `f` again on the result.
pub fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    todo!()
}

/// Return a closure that adds `n` to its argument.
///
/// Replace the whole `todo!()`, and keep the result a closure. It has to
/// outlive this function, so think about who owns `n`.
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    |x| todo!()
}

/// Return a closure that turns `"hi"` into `"[tag] hi"`.
pub fn make_tagger(tag: String) -> impl Fn(&str) -> String {
    |text: &str| todo!()
}

/// Call `action(0)`, `action(1)`, ... up to `action(times - 1)`.
///
/// `FnMut` means the closure may change what it captured. To call it, Rust
/// wants the parameter declared as `mut action`.
pub fn repeat(times: u32, action: impl FnMut(u32)) {
    todo!()
}
