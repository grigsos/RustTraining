## Variables and Mutability

> **What you'll learn:** Immutable-by-default variables, explicit `mut`, shadowing, fixed-size numeric types vs Python's
> arbitrary-precision `int`, when you must write a type and when Rust infers it, and the number habits from Python that go wrong in Rust.
>
> **Difficulty:** 🟢 Beginner
>
> 📌 **See also**: [Ch. 4 — Strings and Printing](ch04-strings-and-printing.md) covers `String` vs `&str` and `println!` formatting.

Two habits from Python change here: a variable keeps its value unless you say otherwise, and every
number has a fixed size. Both sound strict. Both catch real mistakes, such as a price that changes by accident.

### Declaring Variables

In Python a variable can get a new value, and even a new type. In Rust you have to ask for the first with
`mut`, and the second never works.

```python
# Python — everything can change, even the type
orders = 0             # an int
orders = 5             # ✅ Works
orders = "five"        # ✅ Works — and breaks something later

# "Constants" are just convention:
MAX_ORDERS = 1024      # Nothing prevents MAX_ORDERS = 999 later
# With `MAX_ORDERS: Final = 1024`, a type checker complains. Python itself still doesn't.
```

```rust
// Rust — fixed unless you write `mut`
let orders = 0;           // cannot change
// orders = 5;            // ❌ Compile error: cannot assign twice to immutable variable

let mut orders = 0;       // can change
orders = 5;               // ✅ Works
// orders = "five";       // ❌ Still can't change type: expected integer, found `&str`

const MAX_ORDERS: i32 = 1024; // True constant — enforced by the compiler, and you must write the type
```

`&str` in that error is the type of text in quotes. Ch. 4 explains it.

### Key Mental Shift for Python Developers

In Python, a variable is a label on an object. In Rust, a variable is a place that **holds** its value.
Reusing a name looks the same in both, but does something different. Watch `price` at the end:

```python
# Python — one variable, changed twice
price = 300
price = price * 2      # the order has two cups
print(price)           # 600

if True:
    price = price - 50   # happy hour: still the same variable
print(price)           # 550
```

```rust
// Rust — each `let` creates a NEW variable. This is called shadowing.
let price = 300;
let price = price * 2;       // a second variable, made from the first
println!("{price}");         // 600

{
    let price = price - 50;  // a third one, only inside these braces
    println!("{price}");     // 550
}
println!("{price}");         // 600 — the outer `price` was hidden, not changed
```

`{price}` inside the text works like in an f-string.

Why not just use `mut`? Because a name that gets a second `let` can never change by accident in between.
And since it is a new variable, it may even have another type. With `mut` you change the existing one, and its type must stay the same.

***

## Primitive Types Comparison

Python has one `int` and one `float`. Rust has several sizes of each, and most of the time you
use `i32` and `f64`.

### Numeric Types

| Python | Rust | Notes |
|--------|------|-------|
| `int` (no limit) | `i8`, `i16`, `i32`, `i64`, `i128`, `isize` | Fixed size, can be negative |
| `int` (no separate type) | `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | Fixed size, **never** negative |
| `float` (64-bit) | `f32`, `f64` | Python only has the 64-bit one |
| `bool` | `bool` | Same concept, but not a number: `true + 1` does not compile |

The number in the name is the size in bits. A `u8` holds 0 to 255, a `u32` goes up to about 4 billion.

```python
# Python — one integer type, as large as you like
cups = 42                  # int
rating = 4.5               # float — always 64-bit
big = 2 ** 1000            # Still works — 302 digits
```

```rust
// Rust — you choose the size, and the size is a hard limit
let cups: u32 = 42;              // 32 bits, never negative
let rating: f64 = 4.5;           // 64 bits, like Python's float
let big: i128 = 2_i128.pow(100); // No ** operator, use .pow(). 128 bits is the maximum

let million = 1_000_000;         // Underscores for readability, as in Python
let small = 42u8;                // The type can also stand behind the number
```

> **Which one do I pick?** Start with `i32` for whole numbers and `f64` for decimals. Use `u32` if it can never
> be negative, `i64` for large counts, ids and timestamps, and `usize` for lengths and positions in a list.
> Money is best kept in whole cents, in an integer.

### Size Types (Important!)

`usize` is an unsigned integer of 64 bits on your laptop. Lengths and positions always use it.
In Python any `int` can be an index. In Rust the last line needs a conversion, because `till` is an `i32`:

```python
# Python — len() returns an int, and an index is an int
amounts = [450, 300, 250]
till = 2
amount = amounts[till]
```

```rust
// Rust — .len() returns a usize, and an index must be a usize
let amounts = vec![450, 300, 250];     // vec![] makes a list, see Ch. 9
let length: usize = amounts.len();

let till: i32 = 2;
// let amount = amounts[till];         // ❌ the type `[{integer}]` cannot be indexed by `i32`
let amount = amounts[till as usize];   // ✅ `as` converts a number to another number type
```

If you only use a number as an index, make it a `usize` from the start and you need no conversion.

### Type Inference

You rarely write the type of a variable. Rust works it out: whole numbers become `i32` and decimals `f64`,
unless the code around them needs something else. But once the type is known, it is **fixed**:

```rust
let mut amount = 450;   // an i32, although you did not write it
amount = 300;           // ✅ Same type
// amount = 4.5;        // ❌ Error: expected integer, found floating-point number
```

***

## Type Annotations: Optional vs Required

So when do you have to write the type yourself?

| Where | Python | Rust |
|-------|--------|------|
| Local variables | Optional | Inferred, write it only if the compiler asks |
| Function parameters and return values | Optional | **Required** |
| Constants | Optional | **Required** |

Here is a function with types in both languages. Python runs all three calls, and only the last one fails.

```python
# Python — type hints are not checked when the program runs
def add(a: int, b: int) -> int:
    return a + b

print(add(1, 2))         # ✅ 3
print(add("a", "b"))     # 😬 Python doesn't care — prints "ab"
print(add(1, "2"))       # ❌ TypeError, but only once this line runs
```

```rust
// Rust — the compiler is also the type checker
fn add(a: i32, b: i32) -> i32 {
    a + b            // No semicolon: the last line is the return value
}

fn main() {
    println!("{}", add(1, 2));   // 3 — {} is a gap, filled by the value after the comma
}
```

Read the first line of `add` from left to right: `fn` is `def`, the types stand behind each name, and `->` is
the type of the result, as in Python.

A type checker such as `ty` also finds the two bad calls in the Python version. But it is a separate tool that
you can skip. In Rust, a bad call never becomes a program:

```rust,compile_fail,E0308
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    add("a", "b");   // ❌ expected `i32`, found `&str`
}
```

> **Key insight**: In Python, type hints help your IDE and ty but don't affect runtime.
> In Rust, types ARE the program: if they don't fit, there is nothing to run.

***

## Numbers That Bite

Most mistakes you bring from Python are caught by the compiler. These three are not always:
the code can compile and give a different number than you expect.

### 1. Overflow: Integers Have a Limit

The same function twice, called with 255. Python gives 256, and Rust stops.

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

If a number might get too large, say what should happen. Every number type has these three families of methods,
also for subtracting (`saturating_sub`) and multiplying (`saturating_mul`). The first line below prints with `{:?}`, which works like Python's
`repr()`: `checked_add` gives back a "maybe" value and not a plain number.

```rust
let n: u8 = 255;
println!("{:?}", n.checked_add(1));    // None — "it didn't fit", you decide what to do (Ch. 8)
println!("{}", n.saturating_add(1));   // 255 — stay at the maximum
println!("{}", n.wrapping_add(1));     // 0 — wrap around on purpose
```

The same goes for subtraction: with `usize`, `0 - 1` overflows too, because there are no negative values.

### 2. Division and Remainder

Compare the results for `-7`: they differ.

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

// Want Python's answers? These two methods match, if you divide by a positive number:
println!("{}", (-7_i32).div_euclid(2));  // -4
println!("{}", (-7_i32).rem_euclid(2));  // 1
```

`f64::from(1)` is a function that belongs to the type `f64`. Rust writes `::` where Python writes a dot after a class or
module name. The `_i32` only tells Rust which kind of 7 you mean.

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

***

## Practice

**The nightly job.** The job can talk, so now it gets numbers: prices, cups, order counts and hours. Money is always in whole cents, such as 450 for 4.50 euro. A wrong number here is a wrong number on the owner's report, and Rust makes you think about exactly that.

8 quick exercises, one to three minutes each. Start with the first: each one is a piece of [the same system](ch00-introduction.md#the-system-you-work-on).

| Exercise | What you practise | Kind |
|----------|-------------------|-------|
| `ch03 1` | Two prices | predict |
| `ch03 2` | What an order costs | write |
| `ch03 3` | Euros or cents? | predict |
| `ch03 4` | How many failed? | fix |
| `ch03 5` | A busy Saturday | predict |
| `ch03 6` | Cups left | write |
| `ch03 7` | Order 258 | predict |
| `ch03 8` | Which hour was it? | write |
