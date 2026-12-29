# Outline (level 5) - approved 2026-12-29

Part I is rewritten first and read by the owner before the other parts start.

Based on 17 independent chapter audits: 297 findings (140 wrong, 35 outdated, 122 improvements).
The book goes from 17 chapters to 22 shorter core chapters, 2 optional ones and an appendix. "Was" is the old chapter.

| New | Title | Was | Main change |
|---|---|---|---|
| | **Part I - First Steps** | | |
| 1 | Why Rust? | 1 | Company stories rewritten from primary sources; GIL claim corrected in one sentence |
| 2 | Getting Started | 2 | uv, ruff and ty beside cargo, clippy and rustfmt; edition 2024; a "daily loop" |
| 3 | Variables and Types | 3 | Adds "numbers that bite": overflow, division, casts |
| 4 | Strings and Printing | 3 (split) | New room for length, indexing, String vs &str |
| 5 | Control Flow and Functions | 4 | Shorter; methods move to ch. 7 |
| | **Part II - Thinking in Rust** | | |
| 6 | Ownership and Borrowing | 7 (moved up) | A borrow ends at its last use; the errors you will meet; "what should my function take?" |
| 7 | Structs and Methods | 4, 5 (split) | After ownership, so `&self` makes sense |
| 8 | Enums and Pattern Matching | 6 | Exhaustiveness compared fairly with ty; `??` (3.16) as the one "looking ahead" box |
| 9 | Collections | 5 | HashMap order is random; entry API |
| 10 | Error Handling | 9 | When to panic; anyhow is finally taught |
| 11 | Crates and Modules | 8 | Privacy first, then files; workspace fixed |
| | **Part III - Abstractions** | | |
| 12 | Traits and Generics | 10 | One static vs dynamic dispatch section; `Box<dyn Trait>` |
| 13 | Type Conversions | 11 | FromStr and `as` added; broken `try_into` example fixed |
| 14 | Closures and Iterators | 12 | Chains before hand-written iterators; capture rules corrected |
| 15 | Lifetimes and Smart Pointers | 7 (split) | Box, Rc, RefCell, Weak, once traits are known |
| 16 | Testing | 14 (split) | For people who know pytest |
| | **Part IV - Concurrency** | | |
| 17 | Threads | 13 | Scoped threads first; false Send/Sync claims fixed |
| 18 | Async/Await | 13 (split) | Futures and runtimes explained; TaskGroup and JoinSet; own exercise |
| | **Part V - Rust and Python Together** | | |
| 19 | PyO3: Rust Inside Python | 14 | Builds on PyO3 0.30; unsafe becomes the closing section |
| 20 | Idiomatic Rust for Python Developers | 15, 16 (merged) | Python patterns and best practices in one place; benchmarks rerun; memory table corrected |
| 21 | Migrating a Python Project | 15 (split) | A case study that really builds, with honest numbers |
| | **Part VI - Build Something** | | |
| 22 | Capstone: CLI Task Manager | 17 | Built in runnable slices |
| | **Optional** | | |
| 23 | Writing Your Own Macros | 12 (split) | Compared with decorators |
| 24 | Python Without the GIL | new | Short, for the curious |
| A | Appendix: Rosetta Stone and Keywords | 2, 16 | Look-up pages |

Findings files use the OLD chapter numbers and the line numbers of commit 26145f0.

## Rules for the rewrite
- Same voice and layout (STYLE.md). Existing good explanations stay.
- File names get new numbers; each old address redirects to the new page.
- Every Rust block compiles or is marked as an intended error, checked automatically.
