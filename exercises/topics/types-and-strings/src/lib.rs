//! Types and strings: numbers, casts, overflow, `String` vs `&str`, UTF-8, formatting.

#[cfg(any(not(feature = "solutions"), feature = "mine-ex01"))]
pub mod ex01;
#[cfg(all(feature = "solutions", not(feature = "mine-ex01")))]
#[path = "../solutions/ex01.rs"]
pub mod ex01;

#[cfg(any(not(feature = "solutions"), feature = "mine-ex02"))]
pub mod ex02;
#[cfg(all(feature = "solutions", not(feature = "mine-ex02")))]
#[path = "../solutions/ex02.rs"]
pub mod ex02;

#[cfg(any(not(feature = "solutions"), feature = "mine-ex03"))]
pub mod ex03;
#[cfg(all(feature = "solutions", not(feature = "mine-ex03")))]
#[path = "../solutions/ex03.rs"]
pub mod ex03;

#[cfg(any(not(feature = "solutions"), feature = "mine-ex04"))]
pub mod ex04;
#[cfg(all(feature = "solutions", not(feature = "mine-ex04")))]
#[path = "../solutions/ex04.rs"]
pub mod ex04;

#[cfg(any(not(feature = "solutions"), feature = "mine-ex05"))]
pub mod ex05;
#[cfg(all(feature = "solutions", not(feature = "mine-ex05")))]
#[path = "../solutions/ex05.rs"]
pub mod ex05;
