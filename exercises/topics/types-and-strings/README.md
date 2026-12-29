# Types and strings

## Mini-lesson

**Numbers have a size.** `u8` holds 0 to 255, `i32` about ±2 billion, `u64` much
more. `u` means no negative values. `usize` is the type of lengths. `f64` is
Python's `float`. Rust never mixes types for you:

```rust
let n: u32 = 7;
let exact = f64::from(n) / 2.0; // 3.5   (from: never loses anything)
let whole = n / 2;              // 3     (like Python's //)
let cut = 3.9_f64 as u32;       // 3     (as: may lose information)
let low = 257_u32 as u8;        // 1     (only the low bits are kept)
let near = 3.9_f64.round();     // 4.0
```

**Overflow.** Plain `+` panics on overflow in debug builds (which tests use) and
wraps around in release builds. To choose the behaviour yourself:

| Method | 250_u8 plus 10 |
|---|---|
| `checked_add` | `None` (otherwise `Some(result)`) |
| `saturating_add` | `255` |
| `wrapping_add` | `4` |

`_sub` and `_mul` versions exist too. `None` and `Some` form an `Option` (covered
later): `maybe.unwrap_or(fallback)` gives the value, or the fallback.

**Two string types.** `&str` is a borrowed view of text (literals are `&str`).
`String` is text you own and can grow. Take `&str` as a parameter, return a
`String` when you build something new. `&my_string` works as a `&str`.

```rust
let mut s = String::from("ab");
s.push('c');       // one char, single quotes
s.push_str("de");  // a &str, double quotes
let t = "  Hi  ".trim().to_uppercase(); // "HI"
```

**Chars and bytes.** Strings are UTF-8. `len()` counts bytes, not characters:
`"é".len()` is 2. You cannot write `s[0]`. Instead:

```rust
let count = "héllo".chars().count();                  // 5
let first = "héllo".chars().next().unwrap_or('?');    // 'h'
let start: String = "héllo".chars().take(2).collect(); // "hé"
```

**Formatting.** `format!` is an f-string that returns a `String`. Only plain
names fit inside `{}`; pass expressions after the string: `format!("{}", a + 1)`.
Specs: `{x:05}` zero pad, `{x:<8}` left, `{x:>8}` right, `{x:.2}` decimals,
`{x:02x}` hex.

## Exercises
Run one: `cargo test --offline -p types-and-strings --test ex01`
| File | Topic | Level |
|---|---|---|
| `src/ex01.rs` | Numbers and casts | gentle |
| `src/ex02.rs` | Overflow helpers | gentle |
| `src/ex03.rs` | `String` and `&str` | easy |
| `src/ex04.rs` | Chars and bytes | medium |
| `src/ex05.rs` | Formatting | medium |

## Hints
<details><summary>01: hint 1</summary>

Which conversion has to happen before the division?

</details>

<details><summary>01: hint 2</summary>

Use `f64::from`, `.round()` and `as`.

</details>

<details><summary>01: hint 3</summary>

`(dollars * 100.0).round() as u64`; for the last one, `n as u8`.

</details>

<details><summary>02: hint 1</summary>

Match each function to a row of the overflow table.

</details>

<details><summary>02: hint 2</summary>

`order_total` needs a checked method and then a fallback.

</details>

<details><summary>02: hint 3</summary>

`price.checked_mul(quantity).unwrap_or(0)`

</details>

<details><summary>03: hint 1</summary>

Look for string methods that do what Python's `strip`, `lower` and `split` do.

</details>

<details><summary>03: hint 2</summary>

`trim`, `to_lowercase`, `push`, `push_str`, `split_whitespace`.

</details>

<details><summary>03: hint 3</summary>

`line.split_whitespace().next().unwrap_or("")`

</details>

<details><summary>04: hint 1</summary>

Bytes and characters are counted by different calls.

</details>

<details><summary>04: hint 2</summary>

`len()`, `chars().count()`, `chars().next()`, `chars().take(n)`.

</details>

<details><summary>04: hint 3</summary>

`s.chars().take(limit).collect()`

</details>

<details><summary>05: hint 1</summary>

Copy the Python f-string, then adjust.

</details>

<details><summary>05: hint 2</summary>

Drop the `f` in `.2f`. Compute the percentage in a `let` first.

</details>

<details><summary>05: hint 3</summary>

`format!("{item:<8}|{price:>7.2}")`

</details>
