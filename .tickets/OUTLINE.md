# Proposed outline (level 5) - NOT APPROVED YET

Based on 17 independent chapter audits: 297 findings (140 wrong, 35 outdated, 122 improvements).
The book goes from 17 chapters to 25 shorter ones plus an appendix. "Was" is the old chapter.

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
| 17 | Macros | 12 (split) | Compared with decorators |
| | **Part IV - Concurrency** | | |
| 18 | Threads | 13 | Scoped threads first; false Send/Sync claims fixed |
| 19 | Async/Await | 13 (split) | Futures and runtimes explained; TaskGroup and JoinSet; own exercise |
| | **Part V - Rust and Python Together** | | |
| 20 | PyO3: Rust Inside Python | 14 | Builds on PyO3 0.30; unsafe becomes the closing section |
| 21 | Python Patterns in Rust | 15 | Adds class to struct, try/except to Result |
| 22 | Migrating a Python Project | 15 (split) | A case study that really builds, with honest numbers |
| 23 | Best Practices | 16 | Benchmarks rerun; memory table corrected |
| | **Part VI - Build Something** | | |
| 24 | Capstone: CLI Task Manager | 17 | Built in runnable slices |
| 25 | Optional: Python Without the GIL | new | Short, for the curious |
| A | Appendix: Rosetta Stone and Keywords | 2, 16 | Look-up pages |

## Rules for the rewrite
- Same voice and layout (STYLE.md). Existing good explanations stay.
- File names get new numbers; each old address redirects to the new page.
- Every Rust block compiles or is marked as an intended error, checked automatically.
