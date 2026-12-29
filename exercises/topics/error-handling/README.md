# Error handling

## Mini-lesson

**Errors are values.** Rust has no `raise` and no `try`/`except`. A function that can fail says so
in its return type: `Result<T, E>` is either `Ok(value)` or `Err(error)`.

```rust
fn half(n: u32) -> Result<u32, String> {
    if n % 2 != 0 {
        return Err(format!("{n} is odd")); // Python: raise ValueError(...)
    }
    Ok(n / 2)
}
```

**`match` handles both cases.** Forgetting one is a compile error.

```rust
match half(7) {
    Ok(h) => println!("{h}"),
    Err(message) => println!("failed: {message}"),
}
```

**`?` passes the error up.** It unwraps an `Ok`, or returns the `Err` from the current function.
It needs a function that returns a `Result` (or `Option`).

```rust
let q = half(half(20)?)?;
```

**Converting before `?`.** The error types must fit.

```rust
let first = text.chars().next().ok_or("empty")?;       // Option -> Result
let n: u32 = text.parse().map_err(|_| "not a number")?; // swap the error
```

Write the type (`n: u32`). Without it, `parse` does not know what to make, and the error
talks about a strange type called `!`.

`|_| ...` is a closure (a `lambda`) that ignores its argument.

**Your own error enum** lets callers `match` on what went wrong:

```rust
#[derive(Debug)] // lets it be printed with {:?}
enum LoginError { NoSuchUser(String), Locked { minutes: u32 } }
```

**`thiserror`** adds messages and automatic conversion. `derive` generates the code for you.

```rust
#[derive(Debug, thiserror::Error)]
enum LoadError {
    #[error("not a number: {0}")]
    Parse(#[from] std::num::ParseIntError), // now `?` converts for you
    #[error("too big: {0}")]
    TooBig(u32),
}
```

`anyhow` (not needed here) is the other popular crate: one catch-all error type for applications,
while `thiserror` suits code where the caller wants to `match`.

`.unwrap()` crashes the program on `Err`. It is fine in tests, not for errors you expect.

## Exercises

Run one with `cargo test --offline -p error-handling --test ex01` (then `ex02`, and so on).

| # | Topic | Level |
|---|-------|-------|
| 01 | `Result` and `match` | gentle |
| 02 | The `?` operator | gentle |
| 03 | `ok_or` and `map_err` | easy |
| 04 | A custom error enum | medium |
| 05 | `thiserror` and `#[from]` | medium |

## Hints

<details><summary>01: hint 1</summary>

Test `b == 0` before dividing.

</details>

<details><summary>01: hint 2</summary>

Return `Err("...".to_string())` or `Ok(a / b)`.

</details>

<details><summary>01: hint 3</summary>

`match divide(a, b) { Ok(q) => format!(...), Err(m) => format!(...) }`

</details>

<details><summary>02: hint 1</summary>

`let x: i32 = a.parse()?;`

</details>

<details><summary>02: hint 2</summary>

End with `Ok(...)`. For the slice, use `let mut total = 0;` and a `for` loop.

</details>

<details><summary>02: hint 3</summary>

In `add_or_zero`, `match add_texts(a, b)` and use `Err(_) => 0`.

</details>

<details><summary>03: hint 1</summary>

`let (h, m) = text.split_once(':').ok_or(...)?;`

</details>

<details><summary>03: hint 2</summary>

`h.parse().map_err(|_| format!("bad hour: {h}"))?`, and give the variable the type `u32`.

</details>

<details><summary>03: hint 3</summary>

Compare `end` and `start` in minutes before subtracting: `u32` cannot be negative.

</details>

<details><summary>04: hint 1</summary>

`price_of` is a `match` on the string ending in `_ => None`.

</details>

<details><summary>04: hint 2</summary>

`price_of(item).ok_or(VendError::UnknownItem(item.to_string()))?`

</details>

<details><summary>04: hint 3</summary>

`match error { VendError::NotEnoughMoney { missing } => ..., }` and so on.

</details>

<details><summary>05: hint 1</summary>

`#[error("unknown item: {0}")]`, and `BadQuantity(#[from] ParseIntError)`.

</details>

<details><summary>05: hint 2</summary>

`split_once(':').ok_or(...)?`, then `match` the name to get the price.

</details>

<details><summary>05: hint 3</summary>

With `#[from]`, `let qty: u32 = text.parse()?;` is enough.

</details>
