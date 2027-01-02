# Rust for Python Programmers: Complete Training Guide

You know Python. This book teaches you Rust by showing what stays the same and what changes. Almost every chapter
ends with exercises that you can do straight away.

## How to Use This Book

**Self-study format**: Work through Part I (ch 1–5) first — it maps closely to Python concepts you already know. Part II (ch 6–11) starts with ownership, the idea the rest of Rust builds on. Part III (ch 12–16) covers traits, conversions, iterators, smart pointers and testing, Part IV (ch 17–18) threads and async, and Part V (ch 19–21) using Rust and Python together. Part VI (ch 22) is the capstone.

**How to read the code:** most examples come in pairs.

- 🐍 **Python first, quickly.** It shows something you already know. A glance is enough.
- 🦀 **Then the Rust, slowly.** It does the same job. This is the part to read, and the sentence above the pair says what to look for.
- A Rust block on its own shows something Python does not have.
- If a label says that a block **does not compile on purpose**, the error is the lesson.

**Pacing recommendations:**

| Chapters | Topic | Suggested Time | Checkpoint |
|----------|-------|---------------|------------|
| 1–5 | Setup, types, strings, control flow, functions | 1–2 days | You can write small functions with `if`, loops and `match` |
| 6 | Ownership and borrowing | 1–2 days | You can explain *why* `let s2 = s1` invalidates `s1` |
| 7–9 | Structs, enums, pattern matching, collections | 1–2 days | You can define an enum with data and `match` exhaustively on it |
| 10–11 | Error handling, modules | 1 day | You can create a multi-file project that propagates errors with `?` |
| 12–16 | Traits, generics, conversions, closures, iterators, smart pointers, testing | 2–3 days | You can translate a list comprehension to an iterator chain |
| 17–18 | Threads and async | 1–2 days | You can write a thread-safe counter with `Arc<Mutex<T>>` |
| 19 | PyO3 and unsafe | 1 day | You can call a Rust function from Python via PyO3 |
| 20–21 | Migration, best practices | At your own pace | Reference material — consult as you write real code |
| 22 | Capstone project | 2–3 days | Build a complete CLI app tying everything together |

**How to use the exercises:**
- Almost every chapter ends with a **Practice** list. Do those exercises right away, while the chapter is fresh. You can solve them with what you have read so far, plus the short lesson on the exercise page
- Run `uv run tools/play.py` in the repository's main folder and click an exercise: you get an editor, a **Check** button and hints that fit your mistake. From Ch. 7 on you can also work in a terminal: `./ex ch08` in the `exercises` folder checks the exercises of Ch. 8
- **Always try the exercise before opening the answer.** Struggling with the borrow checker is part of learning — the compiler's error messages are your teacher
- If you're stuck for more than 15 minutes, open the hints one by one, then the answer. Study it, then close it and try again from scratch
- Ch. 18 and 19 also have an exercise in the chapter itself, for async and PyO3
- The [Rust Playground](https://play.rust-lang.org/) lets you run code without a local install
- The exercises work offline after a one-time setup, described in `exercises/README.md`

**Your progress:** **My progress**, at the top of every page, shows what you read, what you solved and what to do again. An exercise
comes back on that list when you needed the answer. At the end of a chapter you can say that you have read it, and with the 🔖 next to a heading you
save a section to read again. It works when you open the book with `tools/play.py`, and it stays on your computer.

**Difficulty indicators:**
- 🟢 **Beginner** — Direct translation from Python concepts
- 🟡 **Intermediate** — Requires understanding ownership or traits
- 🔴 **Advanced** — Lifetimes, async internals, or unsafe code

**When you hit a wall:**
- Read the compiler error message carefully — Rust's errors are exceptionally helpful
- Re-read the relevant section; concepts like ownership (ch 6) often click on the second pass
- The [Rust standard library docs](https://doc.rust-lang.org/std/) are excellent — search for any type or method
- For deeper async patterns, see the companion [Async Rust Training](https://microsoft.github.io/RustTraining/async-book/)

## The System You Work On

The exercises are not loose puzzles. They all belong to one program: the **nightly job** of a company with twelve cafés.

All day long, the tills in the cafés send their orders. An order is one line of text: a number, a note, and whether the payment
worked.

```text
1042;no sugar;paid
1043;;failed
1044;card failed, gave cash;PAID
1045;to go;open
```

Every night, your program reads those lines, checks which payments failed, adds up the money, and writes a report for the owner:

```mermaid
flowchart LR
    T["Tills<br/>send orders"] --> R["Read<br/>text to numbers"] --> C["Check<br/>paid or failed?"] --> A["Add up<br/>prices, discounts"] --> O["Report<br/>for the owner"]
    style T fill:#ffeeba
    style O fill:#d4edda
```

Each exercise is one small piece of this, and the exercise page shows which one.

| Chapter | What you build |
|---------|----------------|
| 2 | The job starts, writes its log and counts an order |
| 3 | Prices, percentages, stock and hours, without wrong numbers |
| 4 | Reading the lines from the tills, and writing lines for the report |
| 5 | Rules for discounts and failed payments, and at the end: closing a whole day |
| 6 | Passing the list of orders from step to step without copying or losing it |

From Ch. 7 on, the exercises are still separate ones.

---

## Table of Contents

### Part I — First Steps

#### 1. Why Rust? 🟢
- [The Case for Rust for Python Developers](ch01-introduction-and-motivation.md#the-case-for-rust-for-python-developers)
- [Common Python Pain Points That Rust Addresses](ch01-introduction-and-motivation.md#common-python-pain-points-that-rust-addresses)
- [When to Choose Rust Over Python](ch01-introduction-and-motivation.md#when-to-choose-rust-over-python)
- [Real-World Impact](ch01-introduction-and-motivation.md#real-world-impact)
- [Language Philosophy Comparison](ch01-introduction-and-motivation.md#language-philosophy-comparison)

#### 2. Getting Started 🟢
- [Installation, your first program, and Cargo next to uv](ch02-getting-started.md)

#### 3. Variables and Types 🟢
- [Variables, mutability and the basic types](ch03-built-in-types-and-variables.md)

#### 4. Strings and Printing 🟢
- [`String` vs `&str`, and printing](ch04-strings-and-printing.md)

#### 5. Control Flow and Functions 🟢
- [Conditions, loops, expression blocks and functions](ch05-control-flow.md)

### Part II — Thinking in Rust

#### 6. Ownership and Borrowing 🟡
- [Understanding Ownership](ch06-ownership-and-borrowing.md#understanding-ownership)
- [Move Semantics vs Reference Counting](ch06-ownership-and-borrowing.md#move-semantics-vs-reference-counting)
- [Borrowing and Lifetimes](ch06-ownership-and-borrowing.md#borrowing-and-lifetimes)
- [The Errors You Will Meet](ch06-ownership-and-borrowing.md#the-errors-you-will-meet)
- [What Should My Function Take?](ch06-ownership-and-borrowing.md#what-should-my-function-take)

#### 7. Structs and Methods 🟡
- [Structs vs Classes](ch07-structs-and-methods.md#structs-vs-classes)
- [Methods: self vs &self vs &mut self](ch07-structs-and-methods.md#methods-self-vs-self-vs-mut-self)

#### 8. Enums and Pattern Matching 🟡
- [Algebraic Data Types vs Union Types](ch08-enums-and-pattern-matching.md#algebraic-data-types-vs-union-types)
- [Exhaustive Pattern Matching](ch08-enums-and-pattern-matching.md#exhaustive-pattern-matching)
- [Option for None Safety](ch08-enums-and-pattern-matching.md#option-for-none-safety)

#### 9. Data Structures and Collections 🟡
- [Tuples, Arrays, Slices](ch09-data-structures-and-collections.md#tuples-and-destructuring)
- [Vec vs list, HashMap vs dict](ch09-data-structures-and-collections.md#vec-vs-list)

#### 10. Error Handling 🟡
- [Exceptions vs Result](ch10-error-handling.md#exceptions-vs-result)
- [The ? Operator](ch10-error-handling.md#the--operator)
- [When to Panic](ch10-error-handling.md#when-to-panic)
- [Custom Error Types with thiserror](ch10-error-handling.md#custom-error-types-with-thiserror)
- [anyhow for Applications](ch10-error-handling.md#anyhow-for-applications)

#### 11. Crates and Modules 🟢
- [Rust Modules vs Python Packages](ch11-crates-and-modules.md#rust-modules-vs-python-packages)
- [Crates vs PyPI Packages](ch11-crates-and-modules.md#crates-vs-pypi-packages)

### Part III — Abstractions

#### 12. Traits and Generics 🟡
- [Traits vs Duck Typing](ch12-traits-and-generics.md#traits-vs-duck-typing)
- [Protocols (PEP 544) vs Traits](ch12-traits-and-generics.md#protocols-pep-544-vs-traits)
- [Generic Constraints](ch12-traits-and-generics.md#generic-constraints)

#### 13. From and Into Traits 🟡
- [Type Conversions in Rust](ch13-from-and-into-traits.md#type-conversions-in-rust)
- [From, Into, TryFrom](ch13-from-and-into-traits.md#rust-frominto)
- [String Conversion Patterns](ch13-from-and-into-traits.md#string-conversion-patterns)

#### 14. Closures and Iterators 🟡
- [Closures vs Lambdas](ch14-closures-and-iterators.md#rust-closures-vs-python-lambdas)
- [Iterators vs Generators](ch14-closures-and-iterators.md#iterators-vs-generators)
- [Sorting and Finding the Biggest](ch14-closures-and-iterators.md#sorting-and-finding-the-biggest)

#### 15. Lifetimes and Smart Pointers 🔴
- [References in structs, `Box`, `Rc`, `RefCell`, `Weak`](ch15-lifetimes-and-smart-pointers.md)

#### 16. Testing 🟢
- [`cargo test` next to pytest](ch16-testing.md)

### Part IV — Concurrency

#### 17. Threads 🔴
- [Parallel Threads and the GIL](ch17-concurrency.md#no-gil-true-parallelism)
- [Sharing Data That Changes](ch17-concurrency.md#sharing-data-that-changes)
- [Which Tool When?](ch17-concurrency.md#which-tool-when)

#### 18. Async 🔴
- [async/await vs asyncio](ch18-async.md)

### Part V — Rust and Python Together

#### 19. Calling Rust from Python 🔴
- [PyO3: Rust Extensions for Python](ch19-unsafe-rust-and-ffi.md#pyo3-rust-extensions-for-python)
- [Errors Become Exceptions](ch19-unsafe-rust-and-ffi.md#errors-become-exceptions)
- [Releasing the GIL](ch19-unsafe-rust-and-ffi.md#releasing-the-gil)
- [When and Why to Use Unsafe](ch19-unsafe-rust-and-ffi.md#when-and-why-to-use-unsafe)

#### 20. Idiomatic Rust for Python Developers 🟡
- [Common Python Patterns in Rust](ch20-migration-patterns.md#common-python-patterns-in-rust)
- [Idiomatic Rust for Python Developers](ch20-migration-patterns.md#idiomatic-rust-for-python-developers)
- [Common Pitfalls and Solutions](ch20-migration-patterns.md#common-pitfalls-and-solutions)

#### 21. Migrating a Python Project 🟡
- [Incremental Adoption Strategy](ch21-best-practices.md#incremental-adoption-strategy)
- [Python→Rust Rosetta Stone](ch21-best-practices.md#python--rust-rosetta-stone)
- [Learning Path and Resources](ch21-best-practices.md#learning-path-and-resources)

### Part VI — Build Something

#### 22. Capstone Project: CLI Task Manager 🔴
- [The Project: `rustdo`](ch22-capstone-project.md#the-project-rustdo)
- [Data Model, Storage, Commands, Business Logic](ch22-capstone-project.md#step-1-define-the-data-model-ch-7-8-12-13)
- [Tests and Stretch Goals](ch22-capstone-project.md#step-6-tests-ch-16)

---

## About the Original Author

- Principal Firmware Architect in Microsoft SCHIE (Silicon and Cloud Hardware Infrastructure Engineering) team
- Industry veteran with expertise in security, systems programming (firmware, operating systems, hypervisors), CPU and platform architecture, and C++ systems
- Started programming in Rust in 2017 (@AWS EC2), and has been in love with the language ever since

***
