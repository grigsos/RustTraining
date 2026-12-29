# Unsafe and testing

## Mini-lesson

**Tests are built in.** A test is a function marked `#[test]`; `cargo test` runs them all.
There is nothing to install.

| pytest | Rust |
|--------|------|
| `assert x == y, "msg"` | `assert_eq!(x, y, "msg");` |
| `assert cond` | `assert!(cond);` |
| `pytest.raises(E)` | `assert_eq!(f(), Err(E))`, for functions that return `Result` |
| `pytest.raises(AssertionError, match="...")` | `#[should_panic(expected = "...")]`, for panics |
| `@pytest.mark.parametrize` | a list of cases and a `for` loop |

**Two places for tests.** Files in `tests/` use your crate from outside. A module next to the
code can also see private functions:

```rust
#[cfg(test)]          // compiled only for `cargo test`
mod tests {
    use super::*;     // everything from the file above

    #[test]
    fn doubles() {
        assert_eq!(double(4), 8);
    }
}
```

**Testable code** takes arguments and returns values. Do `input()`/`print()` work at the edge.
Return `Result` for bad input you expect; `panic!` only when the caller has a bug.

**`unsafe`** does not switch the compiler's checks off. It allows a few extra things, such as
reading through a raw pointer, and *you* promise they are correct. Breaking the promise is
undefined behavior: anything may happen, not just an exception. The pattern is a safe function
that checks first, around a block as small as possible:

```rust
fn head(v: &[u8]) -> u8 {
    assert!(!v.is_empty(), "need at least one byte");
    // SAFETY: the slice is not empty, so index 0 exists.
    unsafe { *v.get_unchecked(0) }
}
```

You will rarely need `unsafe` in application code.

## Exercises

Run one with `cargo test --offline -p unsafe-and-testing --test ex01` (then `ex02`, and so on).
In exercise 04, also run your own tests with `--lib ex04` instead of `--test ex04`.

| # | Topic | Level |
|---|-------|-------|
| 01 | Testable functions that return `Result` | gentle |
| 02 | Panics and `#[should_panic]` | gentle |
| 03 | Edge cases, table-driven tests | easy |
| 04 | Write your own tests | medium |
| 05 | A safe wrapper around `unsafe` | medium |

## Hints

<details><summary>01: hint 1</summary>

Deal with zero people before you divide.

</details>

<details><summary>01: hint 2</summary>

`/` gives the share and `%` the leftover. Start with `let mut shares = Vec::new();`.

</details>

<details><summary>01: hint 3</summary>

Loop `for i in 0..people` and push `share + 1` while `i < rest`. For money: `format!("{}.{:02}", ..., ...)`.

</details>

<details><summary>02: hint 1</summary>

`assert!(condition, "message")` panics with that message.

</details>

<details><summary>02: hint 2</summary>

Convert with `u64::from(part)` before multiplying by 100, and back with `as u32`.

</details>

<details><summary>02: hint 3</summary>

`checked_percent` returns `None` for the two bad cases, else `Some(percent(part, whole))`.

</details>

<details><summary>03: hint 1</summary>

A `match` with ranges such as `1..=500` keeps the boundaries readable.

</details>

<details><summary>03: hint 2</summary>

Build the slug one `char` at a time from an empty `String::new()`.

</details>

<details><summary>03: hint 3</summary>

Push `-` only if the slug is not empty and does not already end with `-`. Pop a final one.

</details>

<details><summary>04: hint 1</summary>

`raw.trim().to_lowercase()` does the cleaning.

</details>

<details><summary>04: hint 2</summary>

Return `Err(...)` early for each rule, then `Ok(name)`. `"a".repeat(13)` makes a long input.

</details>

<details><summary>04: hint 3</summary>

`for c in name.chars()`, and return `Err(UsernameError::BadCharacter(c))` at the first bad one.

</details>

<details><summary>05: hint 1</summary>

Write the `if` that rejects bad cases first; the `unsafe` block comes after it.

</details>

<details><summary>05: hint 2</summary>

The last index is `values.len() - 1`, which only works when the slice is not empty.

</details>

<details><summary>05: hint 3</summary>

`unsafe { *values.as_ptr().add(index) }`, after checking `index < values.len()`.

</details>
