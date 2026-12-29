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

1. Pick a topic below and read `topics/<topic>/README.md`: a mini-lesson, then hints.
2. Open `topics/<topic>/src/ex01.rs` and replace each `todo!()`.
3. Check your work from this folder:

   ```bash
   ./ex basics 1            # check exercise 1
   ./ex basics 1 add        # only the tests that use the function `add`
   ./ex basics              # your progress in one topic
   ./ex                     # your progress in all topics (slow the first time)
   ```
4. Stuck? Open the hints one at a time. To see your code next to the answer:

   ```bash
   ./ex answer basics 1     # - is yours, + is the answer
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
cargo test --offline -p basics --test ex01                        # one exercise
cargo test --offline -p basics --test ex01 adds                   # one test
cargo test --offline -p basics --test ex01 --features solutions   # run the official answers
```

With plain cargo, a compile error in one exercise also stops the other exercises of that topic. `./ex` avoids that.

## Topics, in order

1. `basics`
2. `types-and-strings`
3. `control-flow`
4. `collections`
5. `enums`
6. `ownership` (take your time: this is the big one)
7. `modules` (fine to skip at first)
8. `error-handling`
9. `traits-and-generics`
10. `conversions`
11. `closures-and-iterators`
12. `concurrency`
13. `unsafe-and-testing`
14. `python-patterns`
15. `idioms`
16. `capstone`

That is 79 exercises. `./check.sh` is for maintainers: it expects untouched starters.

## Reading offline

- The book with working Run buttons: `uv run tools/play.py` from the repository root. It opens your browser and runs
  Python with uv and Rust with your own compiler, so no internet is needed. Stop it with Ctrl+C.
- The book without buttons: open `site/python-book-2026/index.html`.
- To refresh both after changes to the book: `tools/build_offline.sh` (needs `mdbook` and `mdbook-mermaid`).
- Rust's own documentation: `rustup doc`, or `rustup doc --std` for the standard library.
- What a compiler error means: `rustc --explain E0382`

## Known mistakes in the book (not fixed yet)

| Chapter | The book says | Actually |
|---|---|---|
| 11 | `"42".try_into()` can give an `i32` | It doesn't compile. Use `"42".parse::<i32>()`. |
| 13 | `Vec` is not `Send`/`Sync` | It is. That example fails because `shared` isn't `mut`. |
| 13 | Code won't compile if you forget `Arc` or `Mutex` | A moved integer is copied into each thread: it compiles, and the original stays 0. |
