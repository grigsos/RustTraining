# Conversions

## Mini-lesson

**`From` and `Into`** are for conversions that always work. Write `From`; you get `Into` free.

```rust
struct Metres(u32);
struct Kilometres(u32);
impl From<Kilometres> for Metres {
    fn from(km: Kilometres) -> Self {
        Metres(km.0 * 1000) // `.0` is the first field of a tuple struct
    }
}
let a = Metres::from(Kilometres(2));
let b: Metres = Kilometres(2).into(); // the target type must be known
let wide = u64::from(7_u32);          // Python: nothing to do, ints just grow
```

**`TryFrom` and `TryInto`** are for conversions that can fail. They return a `Result`.

```rust
struct Even(u32);
impl TryFrom<u32> for Even {
    type Error = String; // you choose the error type
    fn try_from(n: u32) -> Result<Self, Self::Error> {
        if n % 2 == 0 { Ok(Even(n)) } else { Err(format!("{n} is odd")) }
    }
}
let small = u8::try_from(300_i32); // Err: does not fit (`300 as u8` silently gives 44)
```

**Text to value: `parse`.** It works for any type with `FromStr`, including your own.

```rust
let n: i32 = "42".parse()?;        // Python: int("42")
let x = "2.5".parse::<f64>();      // a Result, not an exception
```

Note that `"42".try_into()` does **not** give a number. Use `parse`.

**Value to text: `Display`.** It is like `__str__`, and it gives you `to_string()` free.

```rust
use std::fmt;
impl fmt::Display for Metres {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} m", self.0)
    }
}
```

**Flexible parameters.**

```rust
fn keep(name: impl Into<String>) { let owned: String = name.into(); }
fn read(name: impl AsRef<str>) { let view: &str = name.as_ref(); }
```

**`?` converts errors with `From`.** With `impl From<ParseIntError> for MyError`,
using `?` on a `parse` inside a function that returns `Result<_, MyError>` just works.

## Exercises

Run one with `cargo test --offline -p conversions --test ex01` (then `ex02`, and so on).

| # | Topic | Level |
|---|-------|-------|
| 01 | `From` and `Into` | gentle |
| 02 | `Display` and `to_string` | gentle |
| 03 | `impl Into<String>`, `AsRef<str>` | easy |
| 04 | `TryFrom` | easy |
| 05 | `FromStr`, `parse`, error conversion | medium |

## Hints

<details><summary>01: hint 1</summary>

The number inside `Minutes(..)` is `m.0`.

</details>

<details><summary>01: hint 2</summary>

Turn it into a `u64` with `u64::from(...)` before doing anything else.

</details>

<details><summary>01: hint 3</summary>

`Seconds(u64::from(m.0) * 60)`

</details>

<details><summary>02: hint 1</summary>

Use `write!(f, ...)`, with no semicolon after it.

</details>

<details><summary>02: hint 2</summary>

Minutes are `self.0 / 60`, seconds are `self.0 % 60`.

</details>

<details><summary>02: hint 3</summary>

`{:02}` pads a number to two digits. For `numbered`, use `format!`.

</details>

<details><summary>03: hint 1</summary>

Start with `name.into()` or `text.as_ref()`.

</details>

<details><summary>03: hint 2</summary>

Useful methods: `trim`, `to_string`, `to_uppercase`, `chars().count()`.

</details>

<details><summary>03: hint 3</summary>

For the total: `for word in words { total += ...; }` with `let mut total = 0;`

</details>

<details><summary>04: hint 1</summary>

Return `Ok(...)` for good input and `Err(...)` otherwise.

</details>

<details><summary>04: hint 2</summary>

`match n { 1 => ..., other => ... }` for months; `if` chains for percentages.

</details>

<details><summary>04: hint 3</summary>

Check the range first. Then `n as u8` is safe, or `match u8::try_from(n)`.

</details>

<details><summary>05: hint 1</summary>

The `From` impl is one line: wrap `e` in a variant.

</details>

<details><summary>05: hint 2</summary>

`let Some((item, quantity)) = line.split_once(':') else { return Err(...); };`

</details>

<details><summary>05: hint 3</summary>

`quantity.parse()?` for the number, `line.parse::<Order>()?` in the loop.

</details>
