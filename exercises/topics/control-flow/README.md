# Control flow

## Mini-lesson

**`if` gives a value.** No parentheses, braces required, and the condition must be a `bool`
(there is no truthiness: write `n != 0`, not `n`).

```rust
let status = if temp > 100 { "hot" } else { "ok" }; // Python: "hot" if temp > 100 else "ok"
```

**Blocks give a value too.** The last line *without* a semicolon is the result. This also
works for function bodies, so `return` is only needed to leave early.

```rust
let area = {
    let side = 4;
    side * side // add a `;` here and the block produces () instead
};
```

**Three loops.**

```rust
for i in 0..5 {}       // range(5): 0 to 4
for i in 1..=5 {}      // range(1, 6): 1 to 5
while n != 1 {}        // like Python's while
let x = loop {         // like while True
    break 42;          // only `loop` can break with a value
};
```

**Labels** let you leave an outer loop from inside an inner one.

```rust
'outer: for a in 0..10 {
    for b in 0..10 {
        if a * b == 12 { break 'outer; }
    }
}
```

**`match`** checks patterns from top to bottom and must cover every value.

```rust
let word = match (x, y) {
    (0, 0) => "both zero",
    (0, _) | (_, 0) => "one zero",     // `|` means "or", `_` means "anything"
    (a, b) if a == b => "twins",       // guard
    _ => "other",
};
match n { 1..=9 => "digit", _ => "bigger" };
```

## Exercises

Run one with `cargo test --offline -p control-flow --test ex01` (then `ex02`, and so on).

| # | Topic | Level |
|---|-------|-------|
| 01 | `if` as an expression | gentle |
| 02 | `for` over ranges, `while` | gentle |
| 03 | `loop` with `break value`, blocks | easy |
| 04 | `match` on integers and tuples | easy |
| 05 | Labelled `break` | medium |

## Hints

<details><summary>01: hint 1</summary>

Check the under-6 rule first.

</details>

<details><summary>01: hint 2</summary>

Use `if ... else if ... else`, and combine conditions with `||`.

</details>

<details><summary>01: hint 3</summary>

Make the whole chain the last expression: no `let`, no semicolons after the numbers.

</details>

<details><summary>02: hint 1</summary>

You need `let mut` for anything that changes.

</details>

<details><summary>02: hint 2</summary>

Loop over `1..=limit` and test `i % k == 0`. For Collatz, use `while n != 1`.

</details>

<details><summary>02: hint 3</summary>

Parameters cannot be changed: start with `let mut n = n;`.

</details>

<details><summary>03: hint 1</summary>

Start at `p = 1` and keep doubling.

</details>

<details><summary>03: hint 2</summary>

Inside `loop`, write `if p >= n { break p; }`.

</details>

<details><summary>03: hint 3</summary>

For the bill: `let after = { let discount = ...; subtotal - discount };`

</details>

<details><summary>04: hint 1</summary>

Use `match month { ... }` and `match (x, y) { ... }`.

</details>

<details><summary>04: hint 2</summary>

`4 | 6 | 9 | 11 => 30` handles several months in one arm. End with `_`.

</details>

<details><summary>04: hint 3</summary>

For the quadrant, use a guard: `(a, b) if a > 0 && b > 0 => ...`

</details>

<details><summary>05: hint 1</summary>

Start with two ordinary nested loops, then add the label.

</details>

<details><summary>05: hint 2</summary>

For pairs: set `let mut found = (0, 0);`, assign it, then `break 'outer;`.

</details>

<details><summary>05: hint 3</summary>

For the triangle: `'rows: loop { for col in 1..=row { ... break 'rows (row, col); } row += 1; }`

</details>
