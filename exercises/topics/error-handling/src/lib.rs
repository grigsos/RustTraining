// `anyhow` is available to experiment with; no exercise needs it.
use anyhow as _;

#[cfg(not(feature = "solutions"))]
pub mod ex01;
#[cfg(feature = "solutions")]
#[path = "../solutions/ex01.rs"]
pub mod ex01;
#[cfg(not(feature = "solutions"))]
pub mod ex02;
#[cfg(feature = "solutions")]
#[path = "../solutions/ex02.rs"]
pub mod ex02;
#[cfg(not(feature = "solutions"))]
pub mod ex03;
#[cfg(feature = "solutions")]
#[path = "../solutions/ex03.rs"]
pub mod ex03;
#[cfg(not(feature = "solutions"))]
pub mod ex04;
#[cfg(feature = "solutions")]
#[path = "../solutions/ex04.rs"]
pub mod ex04;
#[cfg(not(feature = "solutions"))]
pub mod ex05;
#[cfg(feature = "solutions")]
#[path = "../solutions/ex05.rs"]
pub mod ex05;
