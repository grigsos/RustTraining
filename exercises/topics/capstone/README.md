# Capstone: an expense tracker

## Mini-lesson

You will build a small program in five stages. Each file has its own types, so you
can do the stages in any order and skip one you are stuck on.

**Model first.** An `enum` for a fixed set of choices, a `struct` for a record.
`#[derive(...)]` generates the dull code (`Debug`, `PartialEq`, ...), a bit like `@dataclass`.
Money is whole cents in a `u32`, never a float.

```rust
impl fmt::Display for Point {               // Python's __str__
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {:02})", self.x, self.y)
    }
}
```

**Errors are values.** List what can go wrong in an enum. `thiserror` writes the messages
and `?` returns early, converting the error when a variant has `#[from]`.

```rust
let word = words.next().ok_or(MyError::Empty)?;   // Option -> Result
let n: u32 = word.parse().map_err(|_| MyError::NotANumber)?;
```

**Iterators replace comprehensions**, and `entry` replaces `defaultdict`.

```rust
let sum: u32 = items.iter().filter(|i| i.ok).map(|i| i.size).sum();
*counts.entry(key).or_insert(0) += 1;
```

**serde** derives JSON support: add `Serialize` and `Deserialize`, then call
`serde_json::to_string(&value)` or `serde_json::from_str(text)`.

## Exercises

Run one with `cargo test --offline -p capstone --test ex01` (then `ex02`, and so on).
Plan on 15-25 minutes each.

| # | Stage | Level |
|---|-------|-------|
| 01 | Data model: enum, struct, `Display` | gentle |
| 02 | Parsing a line, with a custom error | medium |
| 03 | Summaries: iterators and `HashMap` | easy |
| 04 | JSON with serde | easy |
| 05 | `run_command`: everything together (do 01, 02 and 04 first: 05 contains their answers) | medium |

## Your reward

When stage 05 passes, run your tracker:

```text
cargo run --offline -p capstone
```

Type `add 3.20 food airport coffee`, then `list`, `summary` and `quit`. Nothing is kept
after you quit: use `save`, copy the JSON, and `load` it next time.

## Hints

<details><summary>01: hint 1</summary>

Do <code>Category</code> first: <code>Expense</code> prints it with <code>{}</code>.

</details>

<details><summary>01: hint 2</summary>

<code>match self</code> gives the name; <code>write!(f, "...")</code> writes it.

</details>

<details><summary>01: hint 3</summary>

The amount is <code>{}.{:02}</code> with <code>cents / 100</code> and <code>cents % 100</code>.

</details>

<details><summary>02: hint 1</summary>

Write them in order. Use <code>split_once('.')</code> for the amount and <code>split_whitespace()</code> for the line.

</details>

<details><summary>02: hint 2</summary>

Check every character with <code>is_ascii_digit</code> before <code>parse</code>. ".5" means 50 cents.

</details>

<details><summary>02: hint 3</summary>

<code>checked_mul</code> and <code>checked_add</code> catch numbers that are too big.

</details>

<details><summary>03: hint 1</summary>

Start with <code>expenses.iter()</code>; <code>sum</code>, <code>max_by_key</code> and <code>filter</code> do most of it.

</details>

<details><summary>03: hint 2</summary>

<code>*totals.entry(e.category).or_insert(0) += e.cents;</code>

</details>

<details><summary>03: hint 3</summary>

Collect the map into a <code>Vec</code>, then <code>sort_by</code> with <code>b.1.cmp(&a.1).then(a.0.cmp(&b.0))</code>.

</details>

<details><summary>04: hint 1</summary>

The <code>rename_all</code> line goes under the <code>derive</code> of <code>Category</code>.

</details>

<details><summary>04: hint 2</summary>

<code>let list: Vec&lt;Expense&gt; = serde_json::from_str(text)?;</code> then look for a zero with <code>find</code>.

</details>

<details><summary>04: hint 3</summary>

In <code>append</code>, check <code>json.trim().is_empty()</code>. End with <code>Ok(to_json(&list)?)</code>.

</details>

<details><summary>05: hint 1</summary>

<code>line.split_once(' ').unwrap_or((line, ""))</code> after trimming, then <code>match</code> on the command.

</details>

<details><summary>05: hint 2</summary>

For <code>remove</code>: parse a <code>usize</code>, use <code>checked_sub(1)</code> and compare with <code>len()</code>.

</details>

<details><summary>05: hint 3</summary>

<code>*expenses = serde_json::from_str(rest)?;</code> replaces the list only on success.

</details>
