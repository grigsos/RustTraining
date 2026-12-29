# Enums and pattern matching

## Mini-lesson

**An enum is a type with a fixed list of variants**, and each variant may carry its own data.
Think of Python's `Enum` and a union of dataclasses rolled into one.

```rust
enum Payment {
    Cash,                                  // no data
    Card(u32),                             // unnamed data
    Transfer { bank: String, days: u32 },  // named fields
}
let p = Payment::Card(1234);
```

**`match` takes a value apart, and must cover every variant.** Forget one and the program does
not compile. Avoid `_` on your own enums, so that new variants are pointed out to you.

```rust
match p {
    Payment::Cash => 0,
    Payment::Card(n) if n > 9000 => 2,     // guard: an extra condition
    Payment::Card(_) => 1,                 // `_` ignores a value
    Payment::Transfer { days, .. } => days // `..` ignores the other fields
}
```

**`Option<T>` replaces `None`.** It is an ordinary enum: `Some(value)` or `None`. An
`Option<u32>` is not a `u32`, so you cannot forget the empty case. (`T` means "any type".)

```rust
if let Some(n) = find_number() {       // only care about one pattern
    println!("{n}");
}
let n = find_number().unwrap_or(0);    // a default. Python: `x if x is not None else 0`

let Some(n) = find_number() else {     // or leave early...
    return;                            // ...the `else` block must leave
};
// `n` is a plain number from here on
```

**`matches!`** turns a pattern into a `bool`: `matches!(p, Payment::Cash | Payment::Card(_))`.

Two things you will see: `#[derive(Debug, Clone, Copy, PartialEq)]` above an enum lets it be
printed, copied and compared with `==`. A `&` before a type (`&Payment`) means the function
only looks at the value; the ownership topic explains it.

## Exercises

Run one with `cargo test --offline -p enums --test ex01` (then `ex02`, and so on).

| # | Topic | Level |
|---|-------|-------|
| 01 | Simple enum, exhaustive `match` | gentle |
| 02 | Variants with data | gentle |
| 03 | Guards and `matches!` | easy |
| 04 | `Option` and `if let` | easy |
| 05 | `let else`, parsing commands | medium |

## Hints

<details><summary>01: hint 1</summary>

Use `match light { ... }` with one arm per variant.

</details>

<details><summary>01: hint 2</summary>

Write the variants in full: `Light::Red => ...`

</details>

<details><summary>01: hint 3</summary>

The whole `match` is the return value: <code>match light { Light::Red => Light::Green, ... }</code>

</details>

<details><summary>02: hint 1</summary>

A pattern can name the data: <code>Delivery::Locker(number)</code>.

</details>

<details><summary>02: hint 2</summary>

For named fields: <code>Delivery::Home { floor, .. } => 5 + floor</code>

</details>

<details><summary>02: hint 3</summary>

Build text with <code>format!("locker {number}")</code>, and use <code>"pickup".to_string()</code>.

</details>

<details><summary>03: hint 1</summary>

Arms are tried from top to bottom: put guarded arms first.

</details>

<details><summary>03: hint 2</summary>

Write <code>Reading::Temperature(c) if c < 0 => "freezing"</code>.

</details>

<details><summary>03: hint 3</summary>

One option: <code>matches!(reading, Reading::Offline) || matches!(reading, Reading::Temperature(c) if c < 0 || c > 30)</code>. If Clippy suggests a range instead, that is fine too.

</details>

<details><summary>04: hint 1</summary>

Return <code>Some(40)</code>, not <code>40</code>. The last arm is <code>_ => None</code>.

</details>

<details><summary>04: hint 2</summary>

Write <code>if let Some(cents) = price_of(item) { ... } else { ... }</code>

</details>

<details><summary>04: hint 3</summary>

In the loop, add <code>price_of(item).unwrap_or(0)</code> to a <code>let mut total</code>.

</details>

<details><summary>05: hint 1</summary>

Handle <code>"home"</code> first with an early <code>return Some(Command::Home);</code>

</details>

<details><summary>05: hint 2</summary>

<code>let Some((word, number)) = line.split_once(' ') else { return None; };</code>

</details>

<details><summary>05: hint 3</summary>

In <code>final_height</code>, loop over <code>lines</code> and <code>match parse_command(line)</code>, with an arm for <code>None => {}</code> or a <code>let else</code> with <code>continue</code>.

</details>
