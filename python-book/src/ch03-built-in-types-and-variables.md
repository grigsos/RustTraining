## Variables and Mutability

> **What you'll learn:** Immutable-by-default variables, explicit `mut`, shadowing, fixed-size numeric types vs Python's
> arbitrary-precision `int`, when you must write a type and when Rust infers it, and the number habits from Python that go wrong in Rust.
>
> **Difficulty:** 🟢 Beginner
>
> 📌 **See also**: [Ch. 4 — Strings and Printing](ch04-strings-and-printing.md) covers `String` vs `&str` and `println!` formatting.

### Python Variable Declaration
```python
# Python — everything is mutable, dynamically typed
count = 0          # Mutable, type inferred as int
count = 5          # ✅ Works
count = "hello"    # ✅ Works — type can change! (dynamic typing)

# "Constants" are just convention:
MAX_SIZE = 1024    # Nothing prevents MAX_SIZE = 999 later
# With `MAX_SIZE: Final = 1024`, a type checker complains. Python itself still doesn't.
```

### Rust Variable Declaration
```rust
// Rust — immutable by default, statically typed
let count = 0;           // Immutable, type inferred as i32
// count = 5;            // ❌ Compile error: cannot assign twice to immutable variable
// count = "hello";      // ❌ Compile error: expected integer, found &str

let mut count = 0;       // Explicitly mutable
count = 5;               // ✅ Works
// count = "hello";      // ❌ Still can't change type

const MAX_SIZE: usize = 1024; // True constant — enforced by compiler, type is mandatory
```

### Key Mental Shift for Python Developers

In Python, variables are labels that point to objects. In Rust, variables are named storage
locations that **own** their values. Reusing a name looks the same in both, but does something different:

```python
# Python — the same label now points to a new object
text = "42"
text = int(text)     # Same name, different type
text = text * 2      # 84

y = 1
if True:
    y = 2            # Same variable: no new scope here
print(y)             # 2
```

```rust
// Rust — each `let` creates a NEW variable. This is called shadowing.
let text = "42";                          // &str
let text = text.parse::<i32>().unwrap();  // Now it's i32 (unwrap = panic if it's not a number, see Ch. 10)
let text = text * 2;                      // 84 — another new variable
println!("{text}");

let y = 1;
{
    let y = 2;       // A new `y` that hides the outer one, only inside these braces
    println!("{y}"); // 2
}
println!("{y}");     // 1 — the outer `y` was hidden, not changed
```

Shadowing is not `mut`: without `let` you change the existing variable, and its type must stay the same.

### Practical Example: Counter
```python
# Python version
class Counter:
    def __init__(self) -> None:
        self.value = 0
    
    def increment(self) -> None:
        self.value += 1
    
    def get_value(self) -> int:
        return self.value

c = Counter()
c.increment()
print(c.get_value())  # 1
```

```rust
// Rust version — don't worry about the details, structs and methods get their own chapter (Ch. 7)
struct Counter {
    value: i64,
}

impl Counter {
    fn new() -> Self {
        Counter { value: 0 }
    }

    fn increment(&mut self) {     // &mut self = I will modify this
        self.value += 1;
    }

    fn get_value(&self) -> i64 {  // &self = I only read this
        self.value
    }
}

fn main() {
    let mut c = Counter::new();   // Must be `mut` to call increment()
    c.increment();
    println!("{}", c.get_value()); // 1
}
```

> **Key difference**: In Rust, `&mut self` in the method signature tells you (and the
> compiler) that `increment` modifies the counter. In Python, any method can mutate
> anything — you have to read the code to know.

***

## Primitive Types Comparison

```mermaid
flowchart LR
    subgraph Python ["Python Types"]
        PI["int<br/>(arbitrary precision)"]
        PF["float<br/>(64-bit only)"]
        PB["bool"]
        PS["str<br/>(Unicode)"]
    end
    subgraph Rust ["Rust Types"]
        RI["i8 / i16 / i32 / i64 / i128<br/>u8 / u16 / u32 / u64 / u128"]
        RF["f32 / f64"]
        RB["bool"]
        RS["String / &str"]
    end
    PI -->|"fixed-size"| RI
    PF -->|"choose precision"| RF
    PB -->|"same"| RB
    PS -->|"owned vs borrowed"| RS
    style Python fill:#ffeeba
    style Rust fill:#d4edda
```

### Numeric Types

| Python | Rust | Notes |
|--------|------|-------|
| `int` (arbitrary precision) | `i8`, `i16`, `i32`, `i64`, `i128`, `isize` | Rust integers have fixed size |
| `int` (unsigned: no separate type) | `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | Explicit unsigned types |
| `float` (64-bit IEEE 754) | `f32`, `f64` | Python only has 64-bit float |
| `bool` | `bool` | Same concept, but not a number: `true + 1` does not compile |
| `complex` | No built-in (use `num` crate) | Rare in systems code |

```python
# Python — one integer type, arbitrary precision
x = 42                     # int — can grow to any size
y = 2.5                    # float — always 64-bit
big = 2 ** 1000            # Still works — 302 digits
```

```rust
// Rust — you choose the size, and the size is a hard limit
let x: i32 = 42;           // 32-bit signed integer
let y: f64 = 2.5;          // 64-bit float (Python's float equivalent)
let big: i128 = 2_i128.pow(100); // No ** operator, use .pow(). 128 bits is the maximum
// For arbitrary precision: use the `num-bigint` crate

// Underscores for readability (like Python's 1_000_000):
let million = 1_000_000;   // Same syntax as Python!

// Type suffix syntax:
let a = 42u8;              // u8
let b = 2.5f32;            // f32
```

> **Which one do I pick?** Start with `i32` for whole numbers and `f64` for decimals. Use `i64` for
> large counts, ids and timestamps, `usize` for lengths and indices, and `u8` for raw bytes.

### Size Types (Important!)

`usize` is an unsigned integer as wide as a pointer (64 bits on your laptop). Lengths and indices always use it.

```python
# Python — len() returns int and indices are int, no distinction
v = [10, 20, 30]
i = 2
item = v[i]
```

```rust
// Rust — .len() returns usize, and indices must be usize
let v = vec![10, 20, 30];        // vec![] makes a list, see Ch. 9
let length: usize = v.len();

let i: i32 = 2;
// let item = v[i];              // ❌ the type `[{integer}]` cannot be indexed by `i32`
let item = v[i as usize];        // ✅ Explicit conversion, fine because we know i is not negative
```

If you only use a number as an index, make it a `usize` from the start and you need no conversion.

### Type Inference

```rust
// Rust infers types but they're FIXED — not dynamic
let x = 42;          // Compiler infers i32 (default integer type)
let y = 2.5;         // Compiler infers f64 (default float type)
let s = "hello";     // Compiler infers &str (string slice)
let v = vec![1, 2];  // Compiler infers Vec<i32>

// You can always be explicit:
let x: i64 = 42;
let y: f32 = 2.5;

// Unlike Python, the type can NEVER change after inference:
let mut x = 42;
// x = "hello";      // ❌ Error: expected integer, found `&str`
x = 43;              // ✅ Same type
```

***

## Type Annotations: Optional vs Required

So when do you have to write the type yourself?

| Where | Python | Rust |
|-------|--------|------|
| Local variables | Optional | Inferred, write it only if the compiler asks |
| Function parameters and return values | Optional | **Required** |
| Constants | Optional | **Required** |
| Class / struct fields | Optional (needed in a `@dataclass`) | **Required** |

### Python Type Hints (Optional, Not Enforced)
```python
# Python — type hints are not checked when the program runs
def add(a: int, b: int) -> int:
    return a + b

add(1, 2)         # ✅
add("a", "b")     # 😬 Python doesn't care — returns "ab"
add(1, "2")       # ❌ TypeError, but only once this line runs

# Union types, Optional
def find(key: str) -> int | None:
    return 42 if key == "answer" else None

# Generic types
def first(items: list[int]) -> int | None:
    return items[0] if items else None

# Type aliases (Python 3.12+)
type UserId = int
type Scores = dict[str, list[int]]
```

A type checker finds both bad calls without running anything. Here is the start of what `uv run ty check` prints:

```text
error[invalid-argument-type]: Argument to function `add` is incorrect
 --> hints.py:6:5
  |
6 | add("a", "b")     # 😬 Python doesn't care — returns "ab"
  |     ^^^ Expected `int`, found `Literal["a"]`
```

But this is a separate tool that you can skip or ignore. Python runs the file either way.

### Rust Type Declarations (Required, Compiler-Enforced)
```rust
use std::collections::HashMap; // Like Python's dict, but you import it

// Rust — the compiler is also the type checker
fn add(a: i32, b: i32) -> i32 {
    a + b            // No semicolon: the last expression is the return value
}

// Optional values use Option<T>, see Ch. 8 (`&` = just looking, see Ch. 6)
fn find(key: &str) -> Option<i32> {
    if key == "answer" { Some(42) } else { None }
}

// Generic types
fn first(items: &[i32]) -> Option<i32> {
    items.first().copied()   // copied(): the number itself, not a reference to it
}

// Type aliases
type UserId = i64;
type Scores = HashMap<String, Vec<i32>>;

fn main() {
    println!("{}", add(1, 2));               // 3
    println!("{:?}", find("answer"));        // Some(42) — {:?} is like repr(), see Ch. 4
    println!("{:?}", first(&[]));            // None
}
```

The bad call from the Python example never becomes a program:

```rust,compile_fail,E0308
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    add("a", "b");   // ❌ expected `i32`, found `&str`
}
```

> **Key insight**: In Python, type hints help your IDE and ty but don't affect runtime.
> In Rust, types ARE the program — the compiler uses them to guarantee memory safety,
> prevent data races, and eliminate null pointer errors.
>
> 📌 **See also**: [Ch. 8 — Enums and Pattern Matching](ch08-enums-and-pattern-matching.md) shows how Rust's type system replaces Python's `Union` types and `isinstance()` checks.

***

## Numbers That Bite

Most mistakes you bring from Python are caught by the compiler. These three are not always:
the code can compile and give a different number than you expect.

### 1. Overflow: Integers Have a Limit

```python
# Python — an int just grows
def add_one(n: int) -> int:
    return n + 1

print(add_one(255))  # 256
```

```rust,should_panic
// Rust — a u8 holds 0 to 255, and there is no 256
fn add_one(n: u8) -> u8 {
    n + 1
}

fn main() {
    println!("{}", add_one(255)); // 💥 panics: attempt to add with overflow
}
```

What happens depends on how you build:

| Build | Result of `add_one(255)` |
|-------|--------------------------|
| `cargo run` (debug) | Panic: the program stops with an error |
| `cargo run --release` | **Silently wraps around to `0`** |
| `255u8 + 1` written directly | Compile error, the compiler can see it coming |

If a number might get too large, say what should happen:

```rust
let n: u8 = 255;
println!("{:?}", n.checked_add(1));    // None — "it didn't fit", you decide what to do
println!("{}", n.saturating_add(1));   // 255 — stay at the maximum
println!("{}", n.wrapping_add(1));     // 0 — wrap around on purpose
```

The same goes for subtraction: with `usize`, `0 - 1` overflows too, because there are no negative values.

### 2. Division and Remainder

```python
# Python — / always gives a float, // rounds down
print(7 / 2)     # 3.5
print(7 // 2)    # 3
print(-7 // 2)   # -4
print(-7 % 2)    # 1
print(1 + 2.5)   # 3.5 — int becomes float by itself
```

```rust
// Rust — / on two integers gives an integer, and cuts towards zero
println!("{}", 7.0 / 2.0);               // 3.5 — floats in, float out
println!("{}", 7 / 2);                   // 3
println!("{}", -7 / 2);                  // -3 ⚠️ not -4
println!("{}", -7 % 2);                  // -1 ⚠️ not 1
// println!("{}", 1 + 2.5);              // ❌ cannot add a float to an integer
println!("{}", f64::from(1) + 2.5);      // 3.5 — convert first

// Want Python's answers? With a positive divisor, these match:
println!("{}", (-7_i32).div_euclid(2));  // -4
println!("{}", (-7_i32).rem_euclid(2));  // 1
```

The negative `%` bites when you wrap an index, such as `(i - 1) % n` with `i = 0`. Python gives the last index.
Rust gives `-1` for an `i32`, and for a `usize` the `i - 1` overflows before `%` even runs. Write `(i + n - 1) % n` instead.

### 3. `as` Never Complains

`as` converts between number types. It never fails, even if the value doesn't fit:

```python
# Python — int() cuts off decimals, and the result always fits
print(int(3.99))   # 3
print(int(-3.99))  # -3
```

```rust
// Rust — `as` cuts off decimals too, but it also squeezes numbers into too few bits
println!("{}", 3.99_f64 as i32);     // 3
println!("{}", -3.99_f64 as i32);    // -3
let big: i32 = 300;
println!("{}", big as u8);           // 44 ⚠️ 300 - 256
let negative: i32 = -1;
println!("{}", negative as usize);   // 18446744073709551615 ⚠️ on a 64-bit machine

// Always fits? Use from. Might not fit? Use try_from.
println!("{}", i64::from(big));               // 300
println!("{}", u8::try_from(big).is_err());   // true — an error you can handle, not a wrong number
```

> **Key insight**: Use `from` when the value always fits, `try_from` when it might not, and keep `as`
> for when you know the value fits or you want the cut-off.
>
> 📌 **See also**: [Ch. 13 — From and Into Traits](ch13-from-and-into-traits.md) explains conversions in full, and
> [Ch. 10 — Error Handling](ch10-error-handling.md) shows what to do with the error from `try_from`.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Temperature Converter</strong> (click to expand)</summary>

**Challenge**: Write a function `celsius_to_fahrenheit(c: f64) -> f64` and a function `classify(temp_f: f64) -> &'static str` that returns "cold", "mild", or "hot" based on thresholds. Print the result for 0, 20, and 35 degrees Celsius. Formatting works much like an f-string: `println!("{c:.1}")` prints `c` with one decimal ([Ch. 4](ch04-strings-and-printing.md) has the rest).

<details>
<summary>🔑 Solution</summary>

```rust
fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

// &'static str = text that is baked into the program, like these three literals
fn classify(temp_f: f64) -> &'static str {
    if temp_f < 50.0 { "cold" }
    else if temp_f < 77.0 { "mild" }
    else { "hot" }
}

fn main() {
    for c in [0.0, 20.0, 35.0] {
        let f = celsius_to_fahrenheit(c);
        println!("{c:.1}°C = {f:.1}°F — {}", classify(f));
    }
}
// 0.0°C = 32.0°F — cold
// 20.0°C = 68.0°F — mild
// 35.0°C = 95.0°F — hot
```

**Key takeaway**: Rust has no implicit int→float, so you write `9.0`, not `9`. `for c in [...]` works just like Python (for `range(n)` you write `0..n`), and `if/else` blocks are expressions.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Safe Scores</strong> (click to expand)</summary>

**Challenge**: A game stores each score in a `u8`.

1. Write `add_points(score: u8, points: u8) -> u8`. A score that gets too high stays at 255.
2. Write `average(a: u8, b: u8) -> f64`. The average of 200 and 101 must be 150.5. Watch out for two traps: the sum, and the division.

<details>
<summary>🔑 Solution</summary>

```rust
fn add_points(score: u8, points: u8) -> u8 {
    score.saturating_add(points)
}

fn average(a: u8, b: u8) -> f64 {
    // Convert first: `a + b` would overflow a u8, and `/ 2` would drop the .5
    (f64::from(a) + f64::from(b)) / 2.0
}

fn main() {
    println!("{}", add_points(100, 50));   // 150
    println!("{}", add_points(250, 50));   // 255
    println!("{}", average(200, 101));     // 150.5
}
```

**Key takeaway**: Convert **before** you calculate. `f64::from(a + b)` is too late: the sum has already overflowed.

</details>
</details>

***
