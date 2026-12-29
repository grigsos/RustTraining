# Exercise ticket

Owner of ONE folder: `exercises/topics/<topic>`. Touch nothing else (no Cargo.toml, no lockfile, no other topic). The learner will be on a plane: no network, no playground.
Audience: a Python developer new to Rust. EASIER than the book: 5 exercises of 5-15 minutes, from gentle to medium.

Files per exercise NN (01-05):
- `src/exNN.rs`: starter. A `//!` header explains the goal, a Python equivalent, and the command to run. Then signatures with `todo!()`. Must COMPILE, with no warnings except unused variables.
- `solutions/exNN.rs`: idiomatic solution with short teaching comments.
- `tests/exNN.rs`: 3-6 tests with helpful assertion messages, `use <crate>::exNN::*;` (hyphens become underscores).
- `src/lib.rs`: for each: `#[cfg(not(feature = "solutions"))] pub mod exNN;` and `#[cfg(feature = "solutions")] #[path = "../solutions/exNN.rs"] pub mod exNN;`
- `README.md`: at most 100 lines. A mini-lesson that stands alone without the book, a table of exercises, and three-step hints in `<details>`.

Learner command: `cargo test --offline -p <topic> --test ex01`. Only use dependencies already in the topic's Cargo.toml.
Use only concepts from the topic and earlier ones (order: basics, types-and-strings, control-flow, collections, enums, ownership, modules, error-handling, traits-and-generics, conversions, closures-and-iterators, concurrency, unsafe-and-testing, python-patterns, idioms, capstone).
Write and test one exercise at a time, so finished ones are usable if you are interrupted.
Done when `exercises/check.sh <topic>` prints only ok lines and `cargo fmt -p <topic> --check` passes. Do not commit. Final reply: at most 8 lines, including the check output.
