## Conditional Statements

> **What you'll learn:** `if`/`else` without parentheses (but with braces), expression blocks (`if` and `match` return a value),
> `loop`/`while`/`for` vs Python's iteration model, and function signatures with mandatory types.
>
> **Difficulty:** 🟢 Beginner

### if/else

```python
# Python
temperature = 72

if temperature > 100:
    print("Too hot!")
elif temperature < 0:
    print("Too cold!")
else:
    print("Just right")
```

```rust
// Rust — braces required, no colons, `else if` not `elif`
let temperature = 72;

if temperature > 100 {
    println!("Too hot!");
} else if temperature < 0 {
    println!("Too cold!");
} else {
    println!("Just right");
}
```

### Important Differences
```rust
// Condition must be a bool — no truthy/falsy
let x = 42;
// if x { }          // ❌ Error: expected `bool`, found integer
if x != 0 { }        // ✅ Explicit comparison required

// In Python, these are all falsy:
// if []:      → False    (empty list)
// if "":      → False    (empty string)
// if 0:       → False    (zero)
// if None:    → False

// In Rust, ONLY bool works in conditions:
let items: Vec<i32> = vec![];   // Vec = Rust's list, see Ch. 9
// if items { }           // ❌ Error
if !items.is_empty() { }  // ✅ Explicit check

let name = "";
// if name { }             // ❌ Error
if !name.is_empty() { }    // ✅ Explicit check
```

***

## Expression Blocks

Most things in Rust are expressions: `if`, `match`, `loop` and plain `{ }` blocks all give
a value. This is a big shift from Python, where `if` and `match` are statements.

```python
# Python — if is a statement (except the ternary)
temperature = 72

if temperature > 100:
    status = "hot"
else:
    status = "ok"

# Or ternary (limited to one expression):
status = "hot" if temperature > 100 else "ok"
```

```rust
// Rust — if is an expression, so there is no separate ternary
let temperature = 72;

let status = if temperature > 100 { "hot" } else { "ok" };

// Blocks are expressions — the last line (without semicolon) is the value
let value = {
    let x = 5;
    let y = 10;
    x + y    // No semicolon → this is the value of the block (15)
};

// match is an expression too
let description = match temperature {
    t if t > 100 => "boiling",
    t if t > 50 => "hot",
    t if t > 20 => "warm",
    _ => "cold",             // `_` matches anything, like Python's `case _:`
};

println!("{status}, {value}, {description}");  // ok, 15, hot
```

The following diagram illustrates the core difference between Python's statement-based and Rust's expression-based control flow:

```mermaid
flowchart LR
    subgraph Python ["Python — Statements"]
        P1["if condition:"] --> P2["result = 'yes'"]
        P1 --> P3["result = 'no'"]
        P2 --> P4["result used later"]
        P3 --> P4
    end

    Python ~~~ Rust
    subgraph Rust ["Rust — Expressions"]
        R1["let result = if cond"] --> R2["{ #quot;yes#quot; }"]
        R1 --> R3["{ #quot;no#quot; }"]
        R2 --> R4["value returned directly"]
        R3 --> R4
    end
    style Python fill:#ffeeba
    style Rust fill:#d4edda
```

> **The semicolon rule**: In Rust, the last expression in a block **without a semicolon**
> is the block's return value. Adding a semicolon makes it a statement, and the block
> gives `()` instead: Rust's "nothing", close to Python's `None`.
> This trips up Python developers initially — it's like an implicit `return`.

One semicolon too many is a mistake everybody makes in the first week:

```rust,compile_fail,E0308
fn add_one(x: i32) -> i32 {
    x + 1;    // ❌ Error: expected `i32`, found `()`
}             //    help: remove this semicolon to return this value
```

> 📌 **See also**: [Ch. 8 — Enums and Pattern Matching](ch08-enums-and-pattern-matching.md) shows what else `match` can do.

***

## Loops and Iteration

### for Loops
```python
# Python
for i in range(5):
    print(i)

items = ["a", "b", "c"]
for item in items:
    print(item)

for i, item in enumerate(items):
    print(f"{i}: {item}")

for key, value in {"x": 1, "y": 2}.items():
    print(f"{key} = {value}")
```

```rust
// Rust
use std::collections::HashMap;

for i in 0..5 {                           // range(5) → 0..5
    println!("{i}");                      // like an f-string, but plain names only
}

let items = vec!["a", "b", "c"];
for item in &items {                      // `&` = just looking; without it the loop uses up the list (Ch. 6)
    println!("{item}");
}

for (i, item) in items.iter().enumerate() {  // enumerate()
    println!("{i}: {item}");
}

// HashMap iteration
let map = HashMap::from([("x", 1), ("y", 2)]);
for (key, value) in &map {                // Order is NOT preserved, unlike dict
    println!("{key} = {value}");
}
```

### Range Syntax

| Python | Rust | Notes |
|--------|------|-------|
| `range(5)` | `0..5` | Half-open (excludes end) |
| `range(1, 10)` | `1..10` | Half-open |
| `range(1, 11)` | `1..=10` | Inclusive (includes end) |
| `range(0, 10, 2)` | `(0..10).step_by(2)` | Step (method, not syntax) |
| `range(9, -1, -1)` | `(0..10).rev()` | Backwards (`10..0` is simply empty) |

### while Loops
```python
# Python
count = 0
while count < 5:
    print(count)
    count += 1

# Infinite loop
n = 1
while True:
    if n * n > 50:
        square = n * n  # Save the result, then leave
        break
    n += 1

print(square)  # 64
```

```rust
// Rust
let mut count = 0;
while count < 5 {
    println!("{count}");
    count += 1;
}

// Infinite loop — use `loop`, not `while true`
let mut n = 1;
let square = loop {     // loop can return a value! (Python can't do this)
    if n * n > 50 {
        break n * n;    // `break` with a value — like return for loops
    }
    n += 1;
};

println!("{square}");   // 64
```

A plain `break;` and `continue;` work just as they do in Python.

### List Comprehensions vs Iterator Chains

Rust has no comprehension syntax. You chain methods instead. Here is a first taste:

```python
# Python — list comprehensions
squares = [x**2 for x in range(10)]
evens = [x for x in range(20) if x % 2 == 0]
```

```rust
// Rust — iterator chains (.map, .filter, .collect)
let squares: Vec<i32> = (0..10).map(|x| x * x).collect();        // |x| x * x is a lambda
let evens: Vec<i32> = (0..20).filter(|x| x % 2 == 0).collect();  // collect() builds the Vec
```

> 📌 **See also**: [Ch. 14 — Closures and Iterators](ch14-closures-and-iterators.md) covers closures, laziness and longer chains.

***

## Functions and Type Signatures

### Function Signatures
```python
# Python — types are optional hints, not enforced at runtime
from collections.abc import Callable


def greet(name: str, greeting: str = "Hello") -> str:
    return f"{greeting}, {name}!"

# *args (and **kwargs)
def sum_all(*numbers: int) -> int:
    return sum(numbers)

# First-class functions
def apply(f: Callable[[int], int], x: int) -> int:
    return f(x)

result = apply(lambda x: x * 2, 5)  # 10
```

```rust
// Rust — parameter types REQUIRED, no defaults
fn greet(name: &str, greeting: &str) -> String {
    format!("{greeting}, {name}!")
}

// No default arguments — one way is an Option (Some(value) or None, see Ch. 8)
fn greet_with_default(name: &str, greeting: Option<&str>) -> String {
    let greeting = greeting.unwrap_or("Hello");
    format!("{greeting}, {name}!")
}

// No *args/**kwargs — use slices or structs
fn sum_all(numbers: &[i32]) -> i32 {    // &[i32] = a view of a list of i32
    numbers.iter().sum()
}

// No return value? Leave out the `->`
fn log(message: &str) {
    println!("[log] {message}");
}

// First-class functions: `impl Fn` accepts any function or closure (Ch. 14)
fn apply(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

let result = apply(|x| x * 2, 5);  // 10
# assert_eq!(result, 10);
# assert_eq!(greet_with_default("Ada", None), greet("Ada", "Hello"));
# assert_eq!(sum_all(&[1, 2, 3]), 6);
# log("done");
```

### Return Values
```python
# Python — return is explicit, None is implicit
def divide(a: float, b: float) -> float | None:
    if b == 0:
        return None  # Or raise an exception
    return a / b
```

```rust
// Rust — last expression is the return value (no semicolon)
fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        return None;    // Early return — this one needs the `return` keyword
    }
    Some(a / b)         // Last expression — implicit return
}
# assert_eq!(divide(1.0, 0.0), None);
# assert_eq!(divide(6.0, 2.0), Some(3.0));
```

### Multiple Return Values
```python
# Python — return a tuple
def min_max(numbers: list[int]) -> tuple[int, int]:
    return min(numbers), max(numbers)

lo, hi = min_max([3, 1, 4, 1, 5])
```

```rust
// Rust — return a tuple (same concept!)
fn min_max(numbers: &[i32]) -> (i32, i32) {
    // min() gives a reference to the number; `*` gets the number itself (Ch. 6)
    let min = *numbers.iter().min().unwrap();  // unwrap() crashes if the list is empty,
    let max = *numbers.iter().max().unwrap();  // just as Python's min([]) raises (Ch. 10)
    (min, max)
}

let (lo, hi) = min_max(&[3, 1, 4, 1, 5]);
# assert_eq!((lo, hi), (1, 5));
```

> 📌 **See also**: [Ch. 7 — Structs and Methods](ch07-structs-and-methods.md) covers methods, and what Python's `self` turns into.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: FizzBuzz with Expressions</strong> (click to expand)</summary>

**Challenge**: Write FizzBuzz for 1..=30 using Rust's expression-based `match`. Each number should print "Fizz", "Buzz", "FizzBuzz", or the number. Use `match (n % 3, n % 5)` as the expression.

**Hint**: You can match both numbers of the pair at once, and `_` means "anything". The first arm is `(0, 0) => String::from("FizzBuzz"),`.

<details>
<summary>🔑 Solution</summary>

```rust
fn main() {
    for n in 1..=30 {
        let result = match (n % 3, n % 5) {
            (0, 0) => String::from("FizzBuzz"),
            (0, _) => String::from("Fizz"),
            (_, 0) => String::from("Buzz"),
            _ => n.to_string(),
        };
        println!("{result}");
    }
}
```

**Key takeaway**: `match` is an expression that returns a value — no need for `if/elif/else` chains. The `_` wildcard works like Python's `case _:`.

</details>
</details>

***

