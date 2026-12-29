## Rust Closures vs Python Lambdas

> **What you'll learn:** Multi-line closures (not just one-expression lambdas), what a closure captures and when it needs `move`,
> `Fn`/`FnMut`/`FnOnce`, the three ways to iterate (`iter`, `iter_mut`, `into_iter`), and iterator chains in place of
> comprehensions, generators and `itertools`.
>
> **Difficulty:** 🟡 Intermediate

### Python Closures and Lambdas
```python
# Python — lambdas are one-expression anonymous functions
from collections.abc import Callable

double = lambda x: x * 2
result = double(5)  # 10

# Full closures capture variables from the enclosing scope:
def make_adder(n: int) -> Callable[[int], int]:
    def adder(x: int) -> int:
        return x + n  # Captures `n` from outer scope

    return adder

add_5 = make_adder(5)
print(add_5(10))  # 15
```

```rust
// Rust — closures use |args| body syntax
let double = |x: i32| x * 2;
let result = double(5);  // 10

// Closures capture variables from the enclosing scope:
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {  // "returns something you can call"
    move |x| x + n       // `move` puts `n` inside the closure (explained below)
}

let add_5 = make_adder(5);
println!("{}", add_5(10));  // 15
# assert_eq!(result, 10);
```

### Closure Syntax Comparison
```text
Python:                              Rust:
─────────                            ─────
lambda x: x * 2                      |x| x * 2
lambda x, y: x + y                   |x, y| x + y
lambda: 42                           || 42

# Multi-line
def f(x):                            |x| {
    y = x * 2                            let y = x * 2;
    return y + 1                         y + 1
                                     }
```

You rarely write types in a closure: the compiler works them out from how you use it. They are then
fixed, so one closure cannot take an `i32` today and a `String` tomorrow.

A nested `fn` is allowed too, but it is **not** a closure. It cannot see the variables around it:

```rust,compile_fail,E0434
fn main() {
    let n = 5;
    fn add_n(x: i32) -> i32 {
        x + n    // ❌ Error: can't capture dynamic environment in a fn item
    }            //    help: use the `|| { ... }` closure form instead
    println!("{}", add_n(10));
}
```

***

## What a Closure Captures

A closure borrows as little as it can. If it only reads a variable, it takes `&`. If it changes the
variable, it takes `&mut`. If it gives the value away, it takes ownership.

```python
# Python — reading is free, changing needs `nonlocal`
def demo() -> None:
    count = 0

    def increment() -> None:
        nonlocal count
        count += 1

    increment()
    increment()
    print(count)  # 2

demo()
```

```rust
// Rust — both sides of the deal are visible
let mut count = 0;
let mut increment = || count += 1;  // Borrows `count` as &mut; calling it changes state, so `mut`

increment();
increment();
println!("{count}");                // 2 — the borrow ended after the last call
```

These are the borrowing rules from [Ch. 6](ch06-ownership-and-borrowing.md). Use `count` *between*
the two calls and the compiler objects, because `increment` is still holding it.

### `move`: Take It With You

A closure that outlives the current function cannot borrow from it. `move` tells it to own
everything it captures: simple `Copy` values such as `i32` are copied in, others such as `String` are moved in.
If the variable is a reference, only the reference goes in, and the value stays where it was.

```rust
let name = String::from("Alice");
let greet = move |greeting: &str| format!("{greeting}, {name}!");  // `name` lives in the closure now

println!("{}", greet("Hello"));   // Hello, Alice!
println!("{}", greet("Bye"));     // Bye, Alice! — still callable many times
// println!("{name}");            // ❌ Error: borrow of moved value: `name`
```

You need `move` in two common cases: when you **return** a closure (like `make_adder`), and when you
hand one to a **thread** ([Ch. 17](ch17-concurrency.md)). Forget it, and the compiler suggests adding it.

### The Late-Binding Surprise
```python
# Python — closures look the variable up when called (late binding!)
funcs = [lambda: i for i in range(3)]
print([f() for f in funcs])  # [2, 2, 2] — surprise! All captured the same `i`

# Fix with default arg trick:
funcs = [lambda i=i: i for i in range(3)]
print([f() for f in funcs])  # [0, 1, 2]
```

```rust
// Rust — `move` gives each closure its own `i`
let funcs: Vec<Box<dyn Fn() -> i32>> = (0..3)
    .map(|i| Box::new(move || i) as Box<dyn Fn() -> i32>)
    .collect();

let results: Vec<i32> = funcs.iter().map(|f| f()).collect();
println!("{results:?}");  // [0, 1, 2]
```

Leave out the `move` and you do not get `[2, 2, 2]`. You get a compiler error, because each closure
would borrow an `i` that is gone by the time you call it. (The `Box<dyn ...>` is there because every
closure has its own type; `Box<dyn Fn() -> i32>` is one common type for them all, see [Ch. 12](ch12-traits-and-generics.md).)

***

## Three Closure Traits: Look, Change, Take

When a function accepts a closure, its signature says what that closure may do:

| Trait | The closure may... | You can call it | Python picture |
|-------|--------------------|-----------------|----------------|
| `Fn` | **look** at its captures | Many times | A normal closure |
| `FnMut` | **change** its captures | Many times, one at a time | A closure with `nonlocal` |
| `FnOnce` | **take** its captures and give them away | Once | No equivalent |

```rust
fn call_twice(f: impl Fn() -> usize) -> usize { f() + f() }     // look
fn repeat(mut f: impl FnMut(), times: u32) {                    // change
    for _ in 0..times { f(); }
}
fn finish(f: impl FnOnce() -> String) -> String { f() }         // take

let name = String::from("Alice");
println!("{}", call_twice(|| name.len()));   // 10 — only looks at `name`

let mut log = Vec::new();
repeat(|| log.push("tick"), 3);              // changes `log`
println!("{log:?}");                         // ["tick", "tick", "tick"]

println!("{}", finish(|| name));             // Alice — gives `name` away
```

You never declare which trait a closure has: the compiler reads its body. Every closure can be called
at least once, so `FnOnce` accepts them all, `FnMut` accepts the first two kinds, and `Fn` is the strictest.
Calling a "take" closure twice does not compile:

```rust,compile_fail,E0382
let name = String::from("Alice");
let give = || name;      // The body hands `name` out, so this is FnOnce

let first = give();
let second = give();     // ❌ Error: use of moved value: `give`
```

> **Key insight**: `move` decides how values get **into** the closure. What the body **does** with them
> decides between `Fn`, `FnMut` and `FnOnce`. That is why the `move` closure `greet` above could be called twice.

***

## Comprehensions vs Iterator Chains

Rust has no comprehensions. You start from an iterator, chain methods on it, and finish with one that
produces a result.

### List Comprehension → map/filter/collect
```python
# Python comprehensions:
users = [("Alice", True), ("Bob", False)]
nested = [[1, 2], [3]]

squares = [x**2 for x in range(10)]
evens = [x for x in range(20) if x % 2 == 0]
names = [name for name, active in users if active]
pairs = [(x, y) for x in range(3) for y in range(3)]
flat = [item for sublist in nested for item in sublist]
```

```rust
// Rust iterator chains:
let users = [("Alice", true), ("Bob", false)];
let nested = vec![vec![1, 2], vec![3]];

let squares: Vec<i32> = (0..10).map(|x| x * x).collect();
let evens: Vec<i32> = (0..20).filter(|x| x % 2 == 0).collect();
let names: Vec<&str> = users.iter()
    .filter(|(_, active)| *active)        // the `if` part
    .map(|(name, _)| *name)               // the part before `for`
    .collect();
let pairs: Vec<(i32, i32)> = (0..3)
    .flat_map(|x| (0..3).map(move |y| (x, y)))  // `move`: the inner closure keeps its own x
    .collect();
let flat: Vec<i32> = nested.into_iter().flatten().collect();
# assert_eq!((squares.len(), evens.len(), names, pairs.len(), flat), (10, 10, vec!["Alice"], 9, vec![1, 2, 3]));
```

`flat_map` is the second `for` of a comprehension: each `x` produces a small iterator, and
`flat_map` joins them into one.

`collect()` can build many types, so you have to name the one you want: either on the variable, or
with the "turbofish" `.collect::<Vec<_>>()`.

### Dict and Set Comprehensions → collect
```python
# Python
words = ["hi", "café", "rust"]
word_lengths = {word: len(word) for word in words}
unique_lengths = {len(word) for word in words}  # {2, 4}
```

```rust
// Rust — the same collect(), another target type
use std::collections::{HashMap, HashSet};

let words = ["hi", "café", "rust"];
let word_lengths: HashMap<&str, usize> = words.iter()
    .map(|w| (*w, w.chars().count()))     // A (key, value) tuple per entry
    .collect();
let unique_lengths: HashSet<usize> = words.iter()
    .map(|w| w.chars().count())           // w.len() counts bytes: 5 for "café"
    .collect();
# assert_eq!((word_lengths["café"], unique_lengths.len()), (4, 2));
```

### `filter_map`: Transform and Drop in One Step

Often the transformation itself can fail. `filter_map` takes a closure that returns an `Option`,
keeps what is inside each `Some`, and drops every `None`:

```python
# Python — the walrus does both jobs
def parse(s: str) -> int | None:
    try:
        return int(s)
    except ValueError:
        return None

raw = ["10", "oops", "32"]
numbers = [n for s in raw if (n := parse(s)) is not None]
print(numbers)  # [10, 32]
```

```rust
// Rust
let raw = ["10", "oops", "32"];
let numbers: Vec<i32> = raw.iter()
    .filter_map(|s| s.parse().ok())       // .ok() turns a Result into an Option
    .collect();
println!("{numbers:?}");                  // [10, 32]
```

***

## `iter`, `iter_mut` and `into_iter`

In Python there is one way to walk a list. In Rust you also choose what happens to the list, with the
same look, change, take as before:

| Method | Each item is | The `Vec` afterwards | Loop shorthand |
|--------|--------------|----------------------|----------------|
| `v.iter()` | `&T` (look) | Still yours | `for x in &v` |
| `v.iter_mut()` | `&mut T` (change) | Still yours, changed | `for x in &mut v` |
| `v.into_iter()` | `T` (take) | Gone | `for x in v` |

```rust
let mut names = vec![String::from("ada"), String::from("bob")];

let total: usize = names.iter().map(|n| n.len()).sum();                    // Look
names.iter_mut().for_each(|n| n.push('!'));                                // Change in place
let shouted: Vec<String> = names.into_iter().map(|n| n + "?").collect();   // Take the Strings
// println!("{names:?}");      // ❌ Error: names was moved by into_iter()

println!("{total} {shouted:?}");   // 6 ["ada!?", "bob!?"]
```

**Where do `&x` and `&&x` come from?** `.iter()` lends you `&i32`. `filter` only peeks at an item to decide
about it, so it adds one more `&` and your closure gets `&&i32`. All three lines below do the same:

```rust
let nums = vec![1, 2, 3, 4];

let a: Vec<i32> = nums.iter().filter(|x| **x > 2).copied().collect();   // Look through both &
let b: Vec<i32> = nums.iter().filter(|&&x| x > 2).copied().collect();   // Or unpack them in the pattern
let c: Vec<i32> = nums.iter().copied().filter(|x| *x > 2).collect();    // Or copy the numbers first
# assert!(a == b && b == c);
```

`.copied()` turns `&i32` into `i32`. For types that are not `Copy`, such as `String`, use `.cloned()`.

***

## Iterators vs Generators

A Python list comprehension is **eager**: it builds the whole list at once. A Rust chain is **lazy**, like a
generator expression: it does nothing until something asks for items.

```python
# Python — a generator expression runs on demand
def square(x: int) -> int:
    print(f"squaring {x}")
    return x * x

squares = (square(x) for x in [1, 2, 3])
print("nothing yet")  # Printed first!
print(next(squares))  # squaring 1, then 1
```

```rust
// Rust — so does every iterator chain
let mut squares = [1, 2, 3].into_iter().map(|x| {
    println!("squaring {x}");
    x * x
});
println!("nothing yet");           // Printed first!
println!("{:?}", squares.next());  // squaring 1, then Some(1)
```

The one who asks is a **consumer**: `collect`, `sum`, `count`, `for_each`, or a `for` loop. Items flow
through the chain one at a time, with no lists in between:

```mermaid
flowchart LR
    A["Source<br/>1, 2, 3, 4"] -->|"one item"| B["filter<br/>is it even?"]
    B -->|"2, later 4"| C["map<br/>x * x"]
    C -->|"4, later 16"| D["collect<br/>Vec: 4, 16"]
    style A fill:#ffeeba
    style D fill:#d4edda
```

> **Key insight**: A chain without a consumer does nothing. `v.iter().map(|x| println!("{x}"));` prints
> nothing, and the compiler warns you: "iterators are lazy and do nothing unless consumed".

### Writing Your Own: No `yield`

Stable Rust has no `yield` yet (the word `gen` is reserved for it). For a small generator, use
`std::iter::successors`, which computes each item from the previous one:

```python
# Python — generators with yield
from collections.abc import Iterator
from itertools import islice


def fibonacci() -> Iterator[int]:
    a, b = 0, 1
    while True:
        yield a
        a, b = b, a + b

print(list(islice(fibonacci(), 10)))  # [0, 1, 1, 2, 3, 5, 8, 13, 21, 34]
```

```rust
// Rust — a start value, and a closure that gives the next one (None would stop)
fn fibonacci() -> impl Iterator<Item = u64> {
    std::iter::successors(Some((0, 1)), |&(a, b)| Some((b, a + b)))
        .map(|(a, _)| a)
}

let first_10: Vec<u64> = fibonacci().take(10).collect();
println!("{first_10:?}");  // [0, 1, 1, 2, 3, 5, 8, 13, 21, 34]
// A u64 overflows after about 90 items; Python's int just keeps growing
```

When there is more state to keep, write a struct and implement `Iterator` for it, like the
`Countdown` in [Ch. 12](ch12-traits-and-generics.md). You write `next`, and every method in this chapter comes for free.

***

## Sorting and Finding the Biggest

Python passes a `key` function. Rust has `_by_key` methods for that, and `_by` methods that compare two items:

```python
# Python
scores = [("Alice", 82), ("Bob", 95), ("Cleo", 82)]

best = max(scores, key=lambda s: s[1])
print(best)  # ('Bob', 95)

by_score = sorted(scores, key=lambda s: (-s[1], s[0]))  # Highest first, then by name
print(by_score)  # [('Bob', 95), ('Alice', 82), ('Cleo', 82)]
```

```rust
// Rust
let mut scores = vec![("Alice", 82), ("Bob", 95), ("Cleo", 82)];

let best = scores.iter().max_by_key(|s| s.1);
println!("{best:?}");      // Some(("Bob", 95)) — None if the list is empty

scores.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));  // Highest first, then by name
println!("{scores:?}");    // [("Bob", 95), ("Alice", 82), ("Cleo", 82)]
```

`a.cmp(&b)` means smallest first, `b.cmp(&a)` means largest first, and `.then(...)` breaks a tie. Two things to watch:

- On a tie, `max_by_key` returns the **last** winner. Python's `max` returns the first.
- Floats have no `cmp`, because of NaN. Use `v.sort_by(f64::total_cmp)` and `v.iter().copied().max_by(f64::total_cmp)`.

***

## From Python to Iterator Methods

| Python | Rust | Notes |
|--------|------|-------|
| `[f(x) for x in it]`, `map(f, it)` | `.map(f)` | Transform each element |
| `[x for x in it if f(x)]`, `filter(f, it)` | `.filter(f)` | Keep matching elements |
| `[y for x in it for y in f(x)]` | `.flat_map(f)` | Nested loops |
| `sum(it)` | `.sum()` | Name the type: `let n: i32 = ...` |
| `min(it)` / `max(it)` | `.min()` / `.max()` | Returns `Option`; not for floats |
| `max(it, key=f)` | `.max_by_key(f)` | Returns `Option`; last one wins a tie |
| `any(f(x) for x in it)` | `.any(f)` | Stops at the first match |
| `all(f(x) for x in it)` | `.all(f)` | Stops at the first failure |
| `next((x for x in it if f(x)), None)` | `.find(f)` | First match, as an `Option` |
| `next(it, default)` | `.next().unwrap_or(default)` | With default |
| `enumerate(it)` | `.enumerate()` | Index + value |
| `zip(a, b)` | `a.zip(b)` | Stops at the shortest |
| `len(list)` | `.len()` on a `Vec`, `.count()` on an iterator | `count` uses the iterator up |
| `reversed(x)` | `.rev()` | Reverse iteration |
| `list(it)` | `.collect::<Vec<_>>()` | Materialize into a collection |
| `sorted(it)` | Collect, then `.sort()` | Sorting needs all items |
| `functools.reduce(f, it, init)` | `.fold(init, f)` | `.reduce(f)` when there is no start value |
| `itertools.chain(a, b)` | `a.chain(b)` | One after the other |
| `itertools.islice(it, 2, 5)` | `.skip(2).take(3)` | Skip, then *how many* |
| `itertools.takewhile(f, it)` | `.take_while(f)` | `dropwhile` is `.skip_while(f)` |
| `itertools.count(1)` | `1..` | A range without an end |
| `itertools.pairwise(v)` | `v.windows(2)` | On a `Vec` or slice |
| `itertools.batched(v, 3)` | `v.chunks(3)` | On a `Vec` or slice; Python 3.12+ |

Missing something? The `itertools` crate adds many more, such as `.sorted()` and `.join(", ")` on any iterator.

### Key Differences

| | Python iterators | Rust iterators |
|---|---|---|
| Lazy? | Generators yes, comprehensions no | Always |
| Write your own | `yield` | `successors`, or `impl Iterator` with `next` |
| The end | `StopIteration` | `None` |
| Reuse | Used up after one pass | Used up after one pass; the compiler stops a second one |
| Types | Hints, checked by `ty` | Checked by the compiler |
| Cost per item | Interpreter work | Usually compiled down to a plain loop |

> 📌 **See also**: [Ch. 9 — Data Structures and Collections](ch09-data-structures-and-collections.md) for `Vec`, `HashMap` and the `entry` API.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Comprehensions to Chains</strong> (click to expand)</summary>

**Challenge**: Translate this Python to Rust. Use one iterator chain for each of the three results.

```python
lines = ["Alice:82", "Bob:95", "broken", "Cleo:78"]

pairs = [line.split(":") for line in lines if ":" in line]
scores = [(name, int(score)) for name, score in pairs]
passed = [name for name, score in scores if score >= 80]
best = max(scores, key=lambda s: s[1])
print(passed, best)  # ['Alice', 'Bob'] ('Bob', 95)
```

**Hint**: `line.split_once(':')` returns `Option<(&str, &str)>`, and `?` works inside a closure that returns an `Option`.

<details>
<summary>🔑 Solution</summary>

```rust
fn main() {
    let lines = ["Alice:82", "Bob:95", "broken", "Cleo:78"];

    let scores: Vec<(&str, i32)> = lines.iter()
        .filter_map(|line| {
            let (name, score) = line.split_once(':')?;  // No ':' → None → dropped
            Some((name, score.trim().parse().ok()?))    // Not a number → dropped; trim() because parse() refuses spaces
        })
        .collect();

    let passed: Vec<&str> = scores.iter()
        .filter(|(_, score)| *score >= 80)
        .map(|(name, _)| *name)
        .collect();

    let best = scores.iter().max_by_key(|(_, score)| *score);

    println!("{passed:?} {best:?}");  // ["Alice", "Bob"] Some(("Bob", 95))
}
```

**Key takeaway**: `filter_map` with `?` is the tidy way to parse messy input. It also skips `"Dan:abc"`, where Python's `int()` would raise. That is handy, but silent: when a bad line should be an error, collect into a `Result<Vec<_>, _>` instead.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Look, Change or Take?</strong> (click to expand)</summary>

**Challenge**: Write `make_counter()`, which returns a closure. Each call of that closure gives the next number: 1, 2, 3. Which of `Fn`, `FnMut` and `FnOnce` belongs in the return type, and why do you need `move`?

<details>
<summary>🔑 Solution</summary>

```rust
fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

fn main() {
    let mut next_id = make_counter();
    println!("{} {} {}", next_id(), next_id(), next_id());  // 1 2 3

    let mut other = make_counter();
    println!("{}", other());  // 1 — it owns its own count
}
```

**Key takeaway**: The closure **changes** its capture, so it is `FnMut`. It needs `move` because `count` would otherwise disappear when `make_counter` returns.

</details>
</details>

***
