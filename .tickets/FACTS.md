# Shared facts (checked 2026-12-29)

Do not contradict this file. If you think an entry is wrong, report it with a source; do not work around it.

## Targets
- Python 3.15 (final since Oct 2026). Label features needing >3.10 as the book already does ("Python 3.12+").
- Rust 1.101, edition 2024. Crates: pyo3 0.30, reqwest 0.13, tokio 1, serde 1, thiserror 2, anyhow 1, mockall 0.15, dirs 7, chrono 0.4, csv 1, rayon 1, clap 4. maturin 1.17.
- Python tooling shown to readers: `uv` (projects, environments, Python versions), `ruff` (lint + format), `ty` (type checking, 1.5). Mention pip/poetry/mypy only for comparison.

## Python
- Default builds of 3.15 STILL have a GIL. A separate free-threaded build (3.13 experimental; officially supported since 3.14, PEP 779) has none. Never write "Python has no GIL" or "the GIL was removed".
- Measured on an Apple M4, 3.15.3, 4 threads doing 4x the CPU work: default build 4.0x the time of one thread, free-threaded 1.0x. Unlocked `counter += 1` from 4 threads x 1,000,000: default build gave 4,000,000 in 5/5 runs (not guaranteed by the language), free-threaded about 1.04 million.
- Free-threaded single-thread overhead averages about 1% (macOS aarch64) to 8% (x86-64 Linux). Importing an extension not marked as safe turns the GIL back on.
- Message: free threading gives parallelism, but not Rust's compile-time protection from data races.
- 3.11 `asyncio.TaskGroup`; 3.12 `def f[T](x: T)` and `type X = ...` (PEP 695); 3.14 t-strings (PEP 750), deferred annotations, `concurrent.interpreters` (PEP 734); 3.15 `lazy import` (PEP 810), `frozendict` (PEP 814), `sentinel` (PEP 661), UTF-8 default (PEP 686).
- 3.16 is ALPHA. Only planned mention: one "looking ahead" box on `x ?? y` (PEP 824), compared with `unwrap_or_else`.

## Rust
- `let-else` 1.65; `async fn` in traits 1.75; `LazyLock`/`LazyCell` 1.80; edition 2024 and async closures 1.85; let chains 1.88 (edition 2024 only); never type stable 1.100.
- Edition 2024 requires `unsafe extern "C" { }` and `#[unsafe(no_mangle)]`; `gen` is reserved.

## PyO3 0.30
- Drop the `extension-module` feature: maturin >= 1.9.4 handles it.
- The guide declares modules inline: `#[pymodule] mod name { ... }`.
- Since 0.28 modules are assumed thread-safe; opt out with `gil_used = true`.

## Decisions by the reader (binding)
- The reader knows Python and wants to learn RUST. Python news earns space only if it helps explain Rust.
- Free threading is NOT a focus: at most one corrective sentence plus a link in ch01 and ch13. The rest goes in a short optional last chapter.
- Level 5 rebuild: new chapters and reordering are allowed, but it must read like the same book.
- Case-study numbers cannot be reproduced: label as illustrative. Benchmarks: rerun or label.
