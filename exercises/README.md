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

## How it works

1. Pick a topic below and read its `README.md`: a mini-lesson, then hints.
2. Open `src/ex01.rs` and replace each `todo!()`.
3. Run the tests from this folder:

   ```bash
   cargo test --offline -p basics --test ex01
   ```
4. Stuck? Open the hints one at a time. The answer is in `solutions/ex01.rs`.

Each file has several small functions. To test only one, add part of its test's name:

```bash
cargo test --offline -p basics --test ex01 adds
```

To run the tests against the official solutions instead of your code (your files are not changed):

```bash
cargo test --offline -p basics --test ex01 --features solutions
```

A panic saying `not yet implemented` only means a `todo!()` is left.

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

- The book: `tools/build_offline.sh` from the repository root (needs `mdbook` and `mdbook-mermaid`), then open
  `site/python-book-2026/index.html`. The "Run" buttons need internet.
- Rust's own documentation: `rustup doc`, or `rustup doc --std` for the standard library.
- What a compiler error means: `rustc --explain E0382`

## Known mistakes in the book (not fixed yet)

| Chapter | The book says | Actually |
|---|---|---|
| 11 | `"42".try_into()` can give an `i32` | It doesn't compile. Use `"42".parse::<i32>()`. |
| 13 | `Vec` is not `Send`/`Sync` | It is. That example fails because `shared` isn't `mut`. |
| 13 | Code won't compile if you forget `Arc` or `Mutex` | A moved integer is copied into each thread: it compiles, and the original stays 0. |
