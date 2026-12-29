# Collections and structs

## Mini-lesson

**Tuples** have a fixed size and each position has its own type.

```rust
let point = (3, "north");
let first = point.0;        // Python: point[0]
let (x, label) = point;     // unpacking, as in Python
```

**Arrays and slices.** An array never grows. A slice is a view into it, not a copy.

```rust
let week: [i32; 7] = [0; 7];   // seven zeros
let weekend = &week[5..];      // type &[i32]; Python's week[5:] would copy
```

Indexing or slicing past the end stops the program (a "panic"). Check `len()` first.

**Structs** hold data, `impl` blocks hold the methods. There is no inheritance.

```rust
struct Counter { value: u32 }

impl Counter {
    fn new() -> Self { Self { value: 0 } }   // call as Counter::new()
    fn get(&self) -> u32 { self.value }      // reads
    fn bump(&mut self) { self.value += 1; }  // changes
}
```

**`Vec<T>`** is the growable list. All items have the same type `T`.

```rust
let mut nums = vec![3, 1, 2];
nums.push(4);                  // append
nums.sort();                   // in place
let has = nums.contains(&3);   // 3 in nums
for n in nums.iter() {}        // n is a reference; *n is the number
```

**`HashMap<K, V>`** is the dict. It must be imported, and it has no fixed order.

```rust
use std::collections::HashMap;

let mut ages: HashMap<String, u32> = HashMap::new();
ages.insert("Ada".to_string(), 36);
*ages.entry("Bob".to_string()).or_insert(0) += 1;   // missing keys start at 0
let age = ages.get("Ada").copied().unwrap_or(0);    // ages.get("Ada", 0)
for (name, age) in ages.iter() {}                   // ages.items()
```

**Borrowing, for now.** `&x` lends a value so a function can read it, and `&mut x` lends it
so the function can change it. A later topic (ownership) explains the rules.
`get` returns an "it may be missing" value; the enums topic explains it.

## Exercises

Run one with `cargo test --offline -p collections --test ex01` (then `ex02`, and so on).

| # | Topic | Level |
|---|-------|-------|
| 01 | Tuples | gentle |
| 02 | Arrays and slices | gentle |
| 03 | Structs and `impl` | easy |
| 04 | `Vec` | easy |
| 05 | `HashMap` and `entry` | medium |

## Hints

<details><summary>01: hint 1</summary>

A tuple is written with parentheses, both as a type and as a value.

</details>

<details><summary>01: hint 2</summary>

Use `/` and `%` for the time. Reach into points with `.0` and `.1`.

</details>

<details><summary>01: hint 3</summary>

`let (name, age) = person;` then `format!("{name} is {age}")`.

</details>

<details><summary>02: hint 1</summary>

`values.len()` is the number of items.

</details>

<details><summary>02: hint 2</summary>

`&values[..3]` is the first three, `&week[5..]` is from index 5 on.

</details>

<details><summary>02: hint 3</summary>

Remember the best index so far, starting at 0, and loop over `1..week.len()`.

</details>

<details><summary>03: hint 1</summary>

Inside a method, fields are `self.width` and `self.height`.

</details>

<details><summary>03: hint 2</summary>

Build a value with `Self { width: ..., height: ... }`.

</details>

<details><summary>03: hint 3</summary>

In `scale`, use `*=` on each field; nothing is returned.

</details>

<details><summary>04: hint 1</summary>

Start with `let mut result = Vec::new();` and return `result` on the last line.

</details>

<details><summary>04: hint 2</summary>

For `unique`, ask `seen.contains(v)` before pushing.

</details>

<details><summary>04: hint 3</summary>

Looping with `values.iter()` gives references: push `*v`.

</details>

<details><summary>05: hint 1</summary>

Adding stock is one line with `entry(...).or_insert(0)`.

</details>

<details><summary>05: hint 2</summary>

For `low_stock`, loop `for (item, amount) in stock.iter()`, push `item.clone()`, then sort.

</details>

<details><summary>05: hint 3</summary>

For groups, start with `let mut groups: HashMap<usize, Vec<String>> = HashMap::new();`, then `groups.entry(word.len()).or_default().push(word.to_string());` (`or_default` inserts an empty `Vec`).

</details>
