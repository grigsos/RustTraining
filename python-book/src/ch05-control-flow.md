## Conditional Statements

> **What you'll learn:** `if`/`else` without parentheses (but with braces), expression blocks (`if` and `match` return a value),
> `loop`/`while`/`for` vs Python's iteration model, and function signatures with mandatory types.
>
> **Difficulty:** 🟢 Beginner

`if`, `for` and `while` work as you expect. New is that almost everything in Rust gives back a value, even an `if`.

### if/else

The logic is the same. Look for the braces, and for `else if`.

```python
# Python
failed = 3

if failed > 100:
    print("The bank is down")
elif failed > 0:
    print("Some orders failed")
else:
    print("All paid")
```

```rust
// Rust — braces required, no colons, `else if` not `elif`
let failed = 3;

if failed > 100 {
    println!("The bank is down");
} else if failed > 0 {
    println!("Some orders failed");
} else {
    println!("All paid");
}
```

### Important Differences

Python accepts anything as a condition, and `0`, `""`, `[]` and `None` count as false. In Rust a condition
must be a `bool`, so you write out the check that Python does for you:

```rust
let failed = 3;
// if failed { }            // ❌ Error: expected `bool`, found integer
if failed != 0 { }          // ✅ Say what you mean

let note = "";
// if note { }              // ❌ Error
if !note.is_empty() { }     // ✅ `!` is Python's `not`
```

Python's `and`, `or` and `not` are written `&&`, `||` and `!`:

```rust
let cups = 2;
let member = true;
if member || cups >= 5 {
    println!("this order gets a discount");
}
```

***

## Expression Blocks

Most things in Rust are expressions: `if`, `match`, `loop` and plain `{ }` blocks all give
a value. This is a big shift from Python, where `if` and `match` are statements.

### `if` Gives a Value

In Python you need either four lines or the special one-line form. In Rust the normal `if` does both:

```python
# Python — if is a statement (except the one-line form)
failed = 3

if failed > 0:
    status = "check"
else:
    status = "ok"

status = "check" if failed > 0 else "ok"   # the same in one line
```

```rust
// Rust — if is an expression: the value of the chosen branch goes into `status`
let failed = 3;
let status = if failed > 0 { "check" } else { "ok" };
println!("{status}");    // check
```

### Blocks Give a Value

Any pair of braces does this. The last line, **without a semicolon**, is the value of the block:

```rust
let total = {
    let coffee = 2 * 300;
    let delivery = 100;
    coffee + delivery    // No semicolon → this is the value of the block
};
println!("{total}");     // 700
```

> **The semicolon rule**: Adding a semicolon to that last line makes it a statement, and the block
> gives `()` instead: Rust's "nothing", close to Python's `None`.

One semicolon too many is a mistake everybody makes in the first week:

```rust,compile_fail,E0308
fn add_one(x: i32) -> i32 {
    x + 1;    // ❌ Error: expected `i32`, found `()`
}             //    help: remove this semicolon to return this value
```

### `match` Gives a Value Too

Read each line as "if it looks like this, the value is that". It is close to Python's `match`, but it gives a
value, and it must cover every case:

```python
# Python — match is a statement, and may forget a case
day = 6
match day:
    case 6 | 7:
        kind = "weekend"
    case 1 | 2 | 3 | 4 | 5:
        kind = "weekday"
    case _:
        kind = "no such day"
print(kind)   # weekend
```

```rust
// Rust — the value of the matching line goes into `kind`
let day = 6;
let kind = match day {
    6 | 7 => "weekend",       // 6 or 7
    1..=5 => "weekday",       // 1 up to and including 5
    _ => "no such day",       // everything else
};
println!("{kind}");   // weekend
```

Leave out the `_` line, and the program does not compile: what should happen for day 8?

> 📌 **See also**: [Ch. 8 — Enums and Pattern Matching](ch08-enums-and-pattern-matching.md) shows what else `match` can do.

***

## Loops and Iteration

### for Loops

`range(5)` becomes `0..5`, and `enumerate` becomes a method. The rest is the same.

```python
# Python
for till in range(5):
    print(till)

for status in ["paid", "failed", "open"]:
    print(status)

statuses = ["paid", "failed", "open"]
for i, status in enumerate(statuses):
    print(f"{i}: {status}")
```

```rust
// Rust
for till in 0..5 {
    println!("{till}");
}

for status in ["paid", "failed", "open"] {
    println!("{status}");
}

let statuses = ["paid", "failed", "open"];
for (i, status) in statuses.iter().enumerate() {
    println!("{i}: {status}");
}
```

`.iter()` walks through a list and leaves the list as it is, and `.enumerate()` adds the numbers.

### Adding Up in a Loop

This is the loop you will write most often: start at 0, add in every round, and use the result at the end.
The total changes, so it needs `mut`:

```rust
let mut total = 0;
for amount in [450, 300, 250] {
    if amount >= 300 {
        total += amount;
    }
}
println!("{total}");   // 750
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

`while` works the same. New is `loop`: it runs until a `break`, and the `break` can hand back a value.
The second loop doubles the waiting time until it is more than 50 minutes:

```python
# Python
left = 3
while left > 0:
    print(f"{left} tries left")
    left -= 1

wait = 1
while True:
    if wait > 50:
        break
    wait *= 2
print(wait)  # 64
```

```rust
// Rust
let mut left = 3;
while left > 0 {
    println!("{left} tries left");
    left -= 1;
}

let mut wait = 1;
let longest = loop {     // use `loop`, not `while true`
    if wait > 50 {
        break wait;      // leaves the loop, and `wait` becomes its value
    }
    wait *= 2;
};
println!("{longest}");   // 64
```

A plain `break;` and `continue;` work just as they do in Python.

### List Comprehensions vs Iterator Chains

Rust has no comprehension syntax. You chain methods instead. This is only a first taste, and you do not need to write it yet:

```python
# Python — list comprehension
doubled = [x * 2 for x in range(5)]
```

```rust
// Rust — iterator chain
let doubled: Vec<i32> = (0..5).map(|x| x * 2).collect();   // |x| x * 2 is a lambda, Vec is Rust's list
```

> 📌 **See also**: [Ch. 14 — Closures and Iterators](ch14-closures-and-iterators.md) covers closures, laziness and longer chains.

***

## Functions and Type Signatures

You have read a few functions already. Here are the rules: every parameter has a type, and the last line is the result.

### Function Signatures

Look at the last line of each function: `report_line` ends without a semicolon and gives back a text, `log` gives back nothing.

```python
# Python — types are optional hints, not enforced at runtime
def report_line(order: int, status: str) -> str:
    return f"order {order}: {status}"

def log(message: str) -> None:
    print(f"[log] {message}")

log(report_line(1042, "paid"))   # [log] order 1042: paid
```

```rust
// Rust — parameter types REQUIRED
fn report_line(order: u32, status: &str) -> String {
    format!("order {order}: {status}")
}

fn log(message: &str) {          // Nothing to return? Leave out the `->`
    println!("[log] {message}");
}

fn main() {
    log(&report_line(1042, "paid"));   // [log] order 1042: paid
}
```

Two things you may miss: Rust has no default arguments and no `*args`. Later chapters show what to use instead.

Parameters are fixed, like any variable. To change one, make your own copy first:

```rust
fn countdown(from: u32) {
    let mut left = from;     // our own copy, and this one may change
    while left > 0 {
        println!("{left}");
        left -= 1;
    }
}
# countdown(2);
```

### Return Values

Use `return` only to leave early. The normal result is the last line.

```python
# Python
def delivery(cups: int) -> int:
    if cups >= 10:
        return 0       # large orders travel for free
    return 100 + cups * 20
```

```rust
// Rust
fn delivery(cups: u32) -> u32 {
    if cups >= 10 {
        return 0;      // Early return — this one needs the `return` keyword
    }
    100 + cups * 20    // Last line — no `return`, no semicolon
}
# assert_eq!((delivery(10), delivery(2)), (0, 140));
```

### Multiple Return Values

Returning two values works as in Python, with a tuple:

```python
# Python — whole euros, and the cents that are left
def split_cents(cents: int) -> tuple[int, int]:
    return cents // 100, cents % 100

euros, rest = split_cents(450)   # 4, 50
```

```rust
// Rust — the same
fn split_cents(cents: u32) -> (u32, u32) {
    (cents / 100, cents % 100)
}

let (euros, rest) = split_cents(450);   // 4, 50
# assert_eq!((euros, rest), (4, 50));
```

> 📌 **See also**: [Ch. 7 — Structs and Methods](ch07-structs-and-methods.md) covers methods, and what Python's `self` turns into.

***

## Practice

**The nightly job.** The job can read a line and do sums with it. Now it has to decide: who gets a discount, what to do when the bank says no, when to stop. At the end of this chapter you put it all together and close a whole day.

8 quick exercises, one to three minutes each. Start with the first: each one is a piece of [the same system](ch00-introduction.md#the-system-you-work-on).

| Exercise | What you practise | Kind |
|----------|-------------------|-------|
| `ch05 1` | Nothing came back | fix |
| `ch05 2` | Any failures? | predict |
| `ch05 3` | Who gets a discount? | write |
| `ch05 4` | The fourth till | predict |
| `ch05 5` | Every tenth coffee | write |
| `ch05 6` | Fifty at a time | write |
| `ch05 7` | The bank says no | write |
| `ch05 8` | Close the day (about 10 minutes) | write |

> **End of Part I.** Did you skip an exercise of Ch. 2–5? This is a good moment to go back to it.
