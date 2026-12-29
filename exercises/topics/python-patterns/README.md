# Python patterns in Rust

## Mini-lesson

**`@dataclass` becomes `struct` plus `derive`.** You ask for each ability by name.

```rust
#[derive(Debug, Clone, PartialEq, Default)] // {:?}, .clone(), ==, zero values
struct Point { x: i32, y: i32 }

let p = Point { x: 3, ..Default::default() }; // y is 0
```

**`with` becomes `Drop`.** Rust calls `drop` when a value's scope ends, also after an early
`return` or `?`. A value made only for this effect is called a guard.

```rust
struct Guard;
impl Drop for Guard {
    fn drop(&mut self) { println!("exit"); } // __exit__
}
let _guard = Guard; // not `let _ = Guard;`, which drops at once
```

A struct that stores a reference names its lifetime: `struct Log<'a> { lines: &'a mut Vec<String> }`
means "a `Log` cannot outlive the list it borrows".

**Dict of dicts becomes map of structs.** Keys that are data stay in a `HashMap`. Keys that
are fixed names become fields, checked by the compiler.

```rust
let mut users: HashMap<String, User> = HashMap::new();
if let Some(user) = users.get_mut("ann") { user.visits += 1; }
```

**Default arguments become a builder.** Setters take `mut self` and return `Self`.

```rust
fn size(mut self, n: u32) -> Self { self.size = n; self }
// Pizza::builder().size(30).build()
```

(Many Python decorators wrap a function; in Rust you pass a closure to a function instead.)

**JSON with serde.** Derive the traits, and the types describe the data.

```rust
#[derive(Serialize, Deserialize)]
struct User {
    #[serde(rename = "userName")] name: String, // JSON key differs
    #[serde(default)] admin: bool,              // may be missing
}
let user: User = serde_json::from_str(r#"{"userName": "ann"}"#)?;
let text = serde_json::to_string(&user)?;
```

For a default other than the type's own, use `#[serde(default = "function_name")]`.
Unlike `json.loads`, a wrong type or missing field is an error right away.
Unknown extra keys are ignored.

## Exercises

Run one with `cargo test --offline -p python-patterns --test ex01` (then `ex02`, and so on).

| # | Python pattern | Level |
|---|----------------|-------|
| 01 | dataclass to struct with derives | gentle |
| 02 | context manager to `Drop` | easy |
| 03 | dict of dicts to typed structs | easy |
| 04 | default arguments to a builder | medium |
| 05 | `json` to serde | medium |

## Hints

<details><summary>01: hint 1</summary>

`title.to_string()` turns a `&str` into an owned `String`.

</details>

<details><summary>01: hint 2</summary>

Build the summary with `format!`, choosing "read" or "unread" with `if`.

</details>

<details><summary>01: hint 3</summary>

`Book { read: true, ..self.clone() }`

</details>

<details><summary>02: hint 1</summary>

`enter` pushes a line, then returns `Section { log, name: name.to_string() }`.

</details>

<details><summary>02: hint 2</summary>

Once the guard exists, push through `self.log`.

</details>

<details><summary>02: hint 3</summary>

In `run_job`: `let mut job = Section::enter(log, "job");` then loop and `return Err(...)`. Do nothing special to exit.

</details>

<details><summary>03: hint 1</summary>

`stock.insert(...)` adds; `stock.values()` visits every item.

</details>

<details><summary>03: hint 2</summary>

For `sell`: `let Some(item) = stock.get_mut(name) else { return Err(...) };`

</details>

<details><summary>03: hint 3</summary>

Check `amount > item.quantity` before subtracting. Collect names into a `Vec`, then `.sort()` it.

</details>

<details><summary>04: hint 1</summary>

`builder` returns a `ConfigBuilder` filled with the defaults.

</details>

<details><summary>04: hint 2</summary>

A setter is two lines: `self.port = port;` then `self`.

</details>

<details><summary>04: hint 3</summary>

`build` returns `Err("...".to_string())` or `Ok(Config { host: self.host, ... })`.

</details>

<details><summary>05: hint 1</summary>

`serde_json::from_str(text)` and `serde_json::to_string(&tasks)` do the work.

</details>

<details><summary>05: hint 2</summary>

Three fields need a `#[serde(...)]` line: `rename`, `default = "..."` and `default`.

</details>

<details><summary>05: hint 3</summary>

Write `fn default_priority() -> u8 { 3 }`. In `complete`, loop with `for task in &mut tasks`.

</details>
