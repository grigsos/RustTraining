# Idiomatic Rust: refactoring practice

## Mini-lesson

Each starter shows clumsy but working "Python-style" Rust in its header comment. You write the
idiomatic version under `todo!()`.

| Habit from Python-style code | Idiomatic Rust |
|---|---|
| `for i in 0..v.len()` | `for x in &v`, or `v.iter().filter(..).map(..).sum()` |
| `&Vec<T>` or `String` parameter | `&[T]` or `&str` |
| `.clone()` to quiet the compiler | borrow |
| return `-1` or `""` for "nothing" | return `Option<T>` |
| `.unwrap()` on input | return `Result<T, E>` and use `?` |
| `return x;` on the last line | `x` |
| one giant function, parallel lists | small functions, a `struct`, a map |

**Iterators** are Python's generator expressions, written left to right. Nothing runs until
`sum`, `collect`, `find` or `reduce` asks for values.

**`?`** means "if this is an error (or `None`), return it now; otherwise give me the value".

## Clippy as your teacher

Clippy is Rust's linter, like `ruff`. It works offline:

```text
cargo clippy --offline -p idioms
cargo clippy --explain needless_range_loop
```

1. First make the tests pass, in any style you like.
2. Run the first command. Each warning names a lint, points at the line and usually shows a fix.
   (On unfinished exercises it says nothing.)
3. Run the second command with any lint name to read why it exists.

To watch it work, paste a clumsy function into the matching `src/exNN.rs` under a new name, such
as `total_passing_clumsy`. You will meet lints such as `ptr_arg`, `needless_range_loop`,
`needless_return` and `len_zero`. Delete the paste afterwards.

`unwrap` is allowed by default. To have every one reported:

```text
cargo clippy --offline -p idioms -- -W clippy::unwrap_used
```

Clippy does not catch everything: it will not tell you that `-1` should have been an `Option`, or
that a function is doing three jobs. That part is design, and the tests and solutions help there.

## Exercises

Run one with `cargo test --offline -p idioms --test ex01` (then `ex02`, and so on).

| # | Refactoring | Level |
|---|-------------|-------|
| 01 | index loops to iterators | gentle |
| 02 | `String` and `clone` to `&str` | easy |
| 03 | `-1` sentinel to `Option` | easy |
| 04 | `unwrap` to `Result` and `?` | medium |
| 05 | one giant function to three small ones | medium |

In 05, `Sale<'a>` holds a borrowed `&str`: the `'a` is a lifetime, saying the struct cannot
outlive the text it points into.

## Hints

<details><summary>01: hint 1</summary>

`scores.iter()` gives the items; you never need their positions.

</details>

<details><summary>01: hint 2</summary>

Use `.filter(..)` and `.sum()`. For words, `.reduce(..)` returns `None` when empty.

</details>

<details><summary>01: hint 3</summary>

`words.iter().map(String::as_str).reduce(|best, w| if ... { w } else { best })`

</details>

<details><summary>02: hint 1</summary>

`name.trim()` is already a `&str`; test it with `.is_empty()`.

</details>

<details><summary>02: hint 2</summary>

Build with `format!`. For initials, use `split_whitespace()` and `chars().next()`.

</details>

<details><summary>02: hint 3</summary>

`.filter_map(|w| w.chars().next()).flat_map(char::to_uppercase).collect()`

</details>

<details><summary>03: hint 1</summary>

`menu.iter().find(..)` returns an `Option` already.

</details>

<details><summary>03: hint 2</summary>

Use `.map(..)` to keep only the price. `sum.checked_div(n)` gives `None` if `n` is 0.

</details>

<details><summary>03: hint 3</summary>

In `receipt_line`, `match price_of(menu, name) { Some(price) => ..., None => ... }`

</details>

<details><summary>04: hint 1</summary>

`line.split_once(':')` returns `Option<(&str, &str)>`.

</details>

<details><summary>04: hint 2</summary>

`.ok_or_else(..)?` handles the colon; `.parse().map_err(..)?` handles the number.

</details>

<details><summary>04: hint 3</summary>

`.map(|l| parse_entry(l).map(|(_, s)| s)).sum()` stops at the first `Err`.

</details>

<details><summary>05: hint 1</summary>

Write `parse_sale` first, then use it in `totals`, then `totals` in `report`.

</details>

<details><summary>05: hint 2</summary>

`log.lines().filter_map(parse_sale)` and `*map.entry(key).or_insert(0) += n`.

</details>

<details><summary>05: hint 3</summary>

Keys come out sorted: `reduce`, replacing the best only on a strictly larger total.

</details>
