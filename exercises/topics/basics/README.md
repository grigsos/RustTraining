# Basics: your first Rust

Run everything from the `exercises/` folder:

```text
cargo test --offline -p basics --test ex01
```

Fill in each `todo!()` in `topics/basics/src/ex01.rs`.

## Mini-lesson

**Functions.** Arguments and result are typed. A last line without `;` is returned.

```rust
fn double(n: i32) -> i32 {
    n * 2
}
```

**Variables.** `let` cannot be changed, `let mut` can. A second `let` with the
same name *shadows* the first: it is a new variable.

```rust
let mut count = 0;
count += 1;
let count = count * 10; // new variable, no mut needed
let (x, y) = (1, 2);    // two at once, as in Python
```

**Numbers.** `i32` can be negative, `u32` cannot, `f64` is Python's `float`.
Integer `/` drops the remainder (`7 / 2` is `3`, `-7 / 2` is `-3`, unlike
Python's `//`). Types never mix silently: write `n as f64 / 2.0`.
Going below zero with a `u32` is an error, not a negative number.

**Booleans and `if`.** Use `&&`, `||`, `!`. Conditions need no parentheses and
must be `bool` (`if count {` fails). `if` gives a value; both branches match.

```rust
let label = if count > 0 { "some" } else { "none" };
```

**Printing.** `println!` prints; `format!` builds a `String` (text you own).

```rust
let price = 2.5;
println!("price: {price:.2}");       // price: 2.50
let code = format!("{:03}", 3 + 4);  // 007
```

To see `println!` output from a test, add `-- --nocapture` to the command.

## Exercises

| # | Topic | Level |
|---|-------|-------|
| 01 | Functions and `format!` | gentle |
| 02 | `let`, `mut`, shadowing | gentle |
| 03 | Integers and floats | easy |
| 04 | `bool` and `if` | easy |
| 05 | Coffee shop receipt (everything) | medium |

Stuck? Compare with `solutions/`, or run them with
`cargo test --offline -p basics --features solutions --test ex01`

## Hints
<details><summary>01: hint 1</summary>

The body is one line, with no semicolon at the end.

</details>

<details><summary>01: hint 2</summary>

`format!` works much like a Python f-string.

</details>

<details><summary>01: hint 3</summary>

Two decimals: `{price:.2}`.

</details>

<details><summary>02: hint 1</summary>

`bill`: start with `let mut total = 0;`.

</details>

<details><summary>02: hint 2</summary>

`final_score`: `let score = ...;` once per step, then the last expression.

</details>

<details><summary>02: hint 3</summary>

`swapped`: `let (a, b) = (b, a);` works like Python.

</details>

<details><summary>03: hint 1</summary>

`/` gives the whole part, `%` the remainder.

</details>

<details><summary>03: hint 2</summary>

`average`: convert the sum with `as f64` *before* dividing by `3.0`.

</details>

<details><summary>03: hint 3</summary>

`clock`: `{minutes:02}` pads with a zero.

</details>

<details><summary>04: hint 1</summary>

A comparison such as `n % 2 == 0` is already a `bool`.

</details>

<details><summary>04: hint 2</summary>

`larger`: `if a > b { ... } else { ... }`, with no semicolons inside.

</details>

<details><summary>04: hint 3</summary>

Use `else if` for Python's `elif`; test the free case first.

</details>

<details><summary>05: hint 1</summary>

`euros`: split with `/ 100` and `% 100`, then pad the cents with `:02`.

</details>

<details><summary>05: hint 2</summary>

`total`: use `let mut amount`, and call `discount(amount)`.

</details>

<details><summary>05: hint 3</summary>

`receipt`: `format!("{} and {}", euros(a), euros(b))`.

</details>
