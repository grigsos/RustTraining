# Offline Rust exercises

Short exercises for Python developers. Everything runs without internet.

## Before you leave (needs internet, 2 minutes)

```bash
cd exercises
source ~/.cargo/env          # makes `cargo` available in this terminal
cargo fetch                  # downloads all dependencies
cargo test --workspace --no-run --offline   # proves it builds offline
```

Then open this `exercises` folder once in your editor, so rust-analyzer can index it.

## The easy way: in your browser

```bash
uv run tools/play.py         # from the repository's main folder
```

Click **🏋 Exercises** at the top of the book. You write your code in the page, **Check** runs the tests, and
**💡 Hint** opens one hint at a time, starting with one that fits your mistake. Your code is saved in the same
files as below, so you can switch between the page, your editor and `./ex`.

## How it works

1. Look up your chapter [in the table below](#when-to-do-which-exercise) and read `topics/<topic>/README.md`: a mini-lesson, then hints.
2. Open `topics/<topic>/src/ex01.rs` and replace each `todo!()`.
3. Check your work from this folder:

   ```bash
   ./ex enums 1             # check exercise 1
   ./ex enums 1 seconds     # only the tests that use the function `seconds`
   ./ex ch08                # your progress in the exercises that belong to Ch. 8
   ./ex enums               # your progress in one topic
   ./ex                     # your progress in all topics (slow the first time)
   ```
4. Stuck? Open the hints one at a time. To see your code next to the answer:

   ```bash
   ./ex answer enums 1      # - is yours, + is the answer
   ```

The answers are in `topics/<topic>/solutions/`, one file per exercise. There are often several good answers:
if the tests pass, yours is right too.

### Reading the result

- `not yet implemented` only means a `todo!()` is left.
- In a failed test, `left` is what your code gave and `right` is what was expected.
- A function that will not compile blocks the others in its file. Put `todo!()` back in it and go on.

Four Python habits give confusing results:

| You write | What happens | Write instead |
|---|---|---|
| `eggs // 6` | `//` starts a comment, so the rest is ignored | `eggs / 6` |
| `n ^ 2` | Compiles, but `^` is XOR (in Python too) | `n * n` or `n.pow(2)` |
| `f"Hi {name}"` | A strange error about a prefix | `format!("Hi {name}")` |
| `"Hi {name}".to_string()` | Compiles, but prints the braces | `format!("Hi {name}")` |

### With plain cargo

`./ex` only saves typing. The same in cargo's own words, using part of a **test's** name for the second one:

```bash
cargo test --offline -p enums --test ex01                         # one exercise
cargo test --offline -p enums --test ex01 green                  # one test
cargo test --offline -p enums --test ex01  --features solutions   # run the official answers
```

With plain cargo, a compile error in one exercise also stops the other exercises of that topic. `./ex` avoids that.

## When to do which exercise

Finish a chapter of the book, then do its exercises while it is fresh. You can solve them with what you have read so far, plus the short lesson of the topic.
`./ex ch08` shows your progress for Ch. 8. Some topics are spread over several chapters.

Chapters 2 to 6 have **quick exercises**: one per screen, one to three minutes each, only in the browser. Your answers and a log
of your attempts are saved in `exercises/my-answers/`, which git ignores. Nothing leaves your computer.

`exercises/my-answers/PROGRESS.md` lists what you read, what you solved and what to do again. It is also the page **My progress** in
the browser. What you write there under "My notes" stays.

<!-- plan -->
| After chapter | Do |
|---------------|----|
| 2. Getting Started | 4 quick ones, in the browser |
| 3. Variables and Types | 8 quick ones, in the browser |
| 4. Strings and Printing | 6 quick ones, in the browser |
| 5. Control Flow and Functions | 8 quick ones, in the browser |
| 6. Ownership and Borrowing | 10 quick ones, in the browser |
| 7. Structs and Methods | `collections` 3, `python-patterns` 1 |
| 8. Enums and Pattern Matching | `enums` 1 2 3 4 5 |
| 9. Data Structures and Collections | `collections` 1 2 4 5 |
| 10. Error Handling | `error-handling` 1 2 3 4 5 |
| 11. Crates and Modules | `modules` 1 2 3 4 |
| 12. Traits and Generics | `traits-and-generics` 1 2 3 4 5 |
| 13. From and Into Traits | `conversions` 1 2 3 4 5, `python-patterns` 5 |
| 14. Closures and Iterators | `closures-and-iterators` 1 2 3 4 5, `idioms` 1 |
| 15. Lifetimes and Smart Pointers | `ownership` 5, `python-patterns` 2 |
| 16. Testing | `unsafe-and-testing` 1 2 3 4 |
| 17. Threads | `concurrency` 1 2 3 4 5 |
| 19. Calling Rust from Python | `unsafe-and-testing` 5 |
| 20. Idiomatic Rust for Python Developers | `python-patterns` 3 4, `idioms` 2 3 4 5 |
| 22. Capstone Project: CLI Task Manager | `capstone` 1 2 3 4 5 |
<!-- end of plan -->

`./check.sh` is for maintainers: it expects untouched starters.

## Reading offline

- The book with working Run buttons: `uv run tools/play.py` from the repository root. It opens your browser and runs
  Python with uv and Rust with your own compiler, so no internet is needed. Stop it with Ctrl+C.
- The book without buttons: open `site/python-book-2026/index.html`.
- To refresh both after changes to the book: `tools/build_offline.sh` (needs `mdbook` and `mdbook-mermaid`).
- Rust's own documentation: `rustup doc`, or `rustup doc --std` for the standard library.
- What a compiler error means: `rustc --explain E0382`
