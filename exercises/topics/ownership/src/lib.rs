#[cfg(any(not(feature = "solutions"), feature = "mine-ex05"))]
pub mod ex05;
#[cfg(all(feature = "solutions", not(feature = "mine-ex05")))]
#[path = "../solutions/ex05.rs"]
pub mod ex05;
