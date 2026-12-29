## Idiomatic Rust for Python Developers

> **What you'll learn:** How everyday Python patterns look in Rust (dict→struct, keyword defaults→`Default`, context manager→`Drop`,
> decorator→wrapper function, module-level singleton→`LazyLock`), ten habits to build, the mistakes most Python developers make,
> and `cargo clippy` beside `ruff`.
>
> **Difficulty:** 🟡 Intermediate

You know the pieces of Rust by now. This chapter is about putting them together the way Rust
developers do, so your code stops looking like Python with braces.

***

## Common Python Patterns in Rust

### Dictionary → Struct

A dict with fixed keys is a struct in disguise. In modern Python you would already write a dataclass:

```python
# Python — from a loose dict to a dataclass
from dataclasses import dataclass

raw = {"name": "Alice", "age": 30, "active": True}
print(raw["name"])        # A typo in the key is a KeyError at run time


@dataclass
class User:
    name: str
    age: int
    active: bool = True


user = User(name="Alice", age=30)
print(user.name)          # A typo here is found by ty
```

```rust
// Rust — a struct from the start
#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
    age: u32,
    active: bool,
}

let user = User { name: "Alice".into(), age: 30, active: true };
println!("{}", user.name);     // A typo here does not compile
```

When is a dict still a `HashMap`? Ask who chooses the keys:

| The keys are... | Python | Rust |
|---|---|---|
| Known while you write the code | `@dataclass` | `struct` |
| Known only from the data (words, user ids) | `dict[str, int]` | `HashMap<String, i32>` |
| A fixed set of options | `Enum` as key | `enum` as key, or a `match` |
| JSON from outside | pydantic model | `struct` with `serde` ([Ch. 13](ch13-from-and-into-traits.md)) |

> 📌 **See also**: [Ch. 7 — Structs](ch07-structs-and-methods.md) for methods, and [Ch. 9 — Collections](ch09-data-structures-and-collections.md) for `HashMap` and the entry API.

### Default Arguments → `Default`

Rust has no default arguments and no keyword arguments. For one or two options, take an `Option`.
For more, use a struct that implements `Default`, and name only the fields you change:

```python
# Python — keyword arguments with defaults
def connect(host: str, *, port: int = 5432, timeout: int = 30, tls: bool = True) -> str:
    return f"{host}:{port} timeout={timeout} tls={tls}"


print(connect("db.local", timeout=5))  # db.local:5432 timeout=5 tls=True
```

```rust
// Rust — an options struct with Default
struct ConnectOptions {
    port: u16,
    timeout: u32,
    tls: bool,
}

impl Default for ConnectOptions {
    fn default() -> Self {
        Self { port: 5432, timeout: 30, tls: true }
    }
}

fn connect(host: &str, options: &ConnectOptions) -> String {
    let ConnectOptions { port, timeout, tls } = options;
    format!("{host}:{port} timeout={timeout} tls={tls}")
}

let options = ConnectOptions { timeout: 5, ..Default::default() };   // The rest: defaults
println!("{}", connect("db.local", &options));   // db.local:5432 timeout=5 tls=true
```

If every default is "zero, empty or false", `#[derive(Default)]` writes the `impl` for you.

### Context Manager → RAII (`Drop`)

Files, locks and sockets clean up after themselves in Rust. The cleanup runs when the owner goes out of
scope, so there is no `with` to forget. For your own cleanup, implement `Drop`:

```python
# Python — a context manager
from collections.abc import Generator
from contextlib import contextmanager


@contextmanager
def section(name: str) -> Generator[None]:
    print(f"start {name}")
    try:
        yield
    finally:
        print(f"end {name}")


with section("load"):
    print("working")
print("after")
```

```rust
// Rust — a guard: Drop runs when the value goes out of scope
struct Section(String);

impl Section {
    fn new(name: &str) -> Self {
        println!("start {name}");          // __enter__
        Section(name.to_string())
    }
}

impl Drop for Section {
    fn drop(&mut self) {
        println!("end {}", self.0);        // __exit__
    }
}

{
    let _section = Section::new("load");   // The block is the `with` body
    println!("working");
}                                          // `end load` is printed here
println!("after");
```

Both print `start load`, `working`, `end load`, `after`. Three things to know:

- **Write `_section`, not `_`.** `let _ = Section::new("load");` drops the guard at once, before the work starts.
- **Early exits are safe.** `drop` also runs after `return` or `?`, and normally during a panic.
- **`drop` cannot return an error.** If closing can fail and you care, offer a method such as `finish(self) -> Result<...>`.

### Decorator → Wrapper Function

A decorator takes a function and returns a new one. The simple Rust form is a function that takes a closure:

```python
# Python — a typed decorator
import time
from collections.abc import Callable
from functools import wraps


def timed[**P, R](func: Callable[P, R]) -> Callable[P, R]:
    @wraps(func)
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> R:
        start = time.perf_counter()
        result = func(*args, **kwargs)
        print(f"took {time.perf_counter() - start:.4f}s")
        return result

    return wrapper


@timed
def total(limit: int) -> int:
    return sum(range(limit))


print(total(1_000))  # 499500
```

```rust
// Rust — a function that runs a closure
use std::time::Instant;

fn timed<R>(name: &str, work: impl FnOnce() -> R) -> R {
    let start = Instant::now();
    let result = work();
    println!("{name} took {:.4?}", start.elapsed());
    result
}

fn total(limit: u64) -> u64 {
    (0..limit).sum()
}

println!("{}", timed("total", || total(1_000)));   // 499500
```

The difference: Python wraps the *definition*, Rust wraps the *call*. You see at the call site that something
extra happens. Attributes such as `#[derive(...)]` and `#[tokio::main]` look like decorators, but they are
macros: they write code at compile time.

### Data Pipeline → Iterators and `Result`

```python
# Python — count large sales per region
import csv
import io
from collections import Counter

DATA = "region,amount\nnorth,250\nsouth,80\nnorth,120\nwest,300\n"


def top_regions(text: str, limit: int) -> list[tuple[str, int]]:
    counts = Counter(
        row["region"]
        for row in csv.DictReader(io.StringIO(text))
        if float(row["amount"]) > 100
    )
    return counts.most_common(limit)


print(top_regions(DATA, 2))  # [('north', 2), ('west', 1)]
```

```rust
// Rust — the same, with typed rows
use std::collections::HashMap;

#[derive(serde::Deserialize)]
struct Sale {
    region: String,
    amount: f64,
}

fn top_regions(text: &str, limit: usize) -> Result<Vec<(String, usize)>, csv::Error> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for sale in csv::Reader::from_reader(text.as_bytes()).deserialize() {
        let sale: Sale = sale?;                       // A bad row stops us, like float() in Python
        if sale.amount > 100.0 {
            *counts.entry(sale.region).or_default() += 1;
        }
    }
    let mut top: Vec<_> = counts.into_iter().collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));   // Count, then name
    top.truncate(limit);
    Ok(top)
}

let data = "region,amount\nnorth,250\nsouth,80\nnorth,120\nwest,300\n";
println!("{:?}", top_regions(data, 2)?);              // [("north", 2), ("west", 1)]
# Ok::<(), csv::Error>(())
```

- **Don't write `.flatten()` over a list of `Result`s to make the errors go away.** It drops bad rows and says nothing.
- **Sort ties on purpose.** `most_common` keeps first-seen order for equal counts. A `HashMap` has no order, so
  without `then_with` the answer could change from run to run.

### Global Config → `LazyLock`

```python
# Python — load once, on first use
from functools import cache


@cache
def get_config() -> dict[str, str]:
    print("loading")
    return {"host": "db.local"}


print(get_config()["host"])
print(get_config()["host"])  # "loading" is printed only once
```

```rust
// Rust — LazyLock runs its closure on first use (Rust 1.80+)
use std::sync::LazyLock;

struct Config {
    host: String,
}

static CONFIG: LazyLock<Config> = LazyLock::new(|| {
    println!("loading");
    Config { host: "db.local".into() }
});

println!("{}", CONFIG.host);
println!("{}", CONFIG.host);    // "loading" is printed only once
```

If the value is known only at run time, for example from a command-line argument, use `OnceLock` and call `set`.
Better still, load the config in `main` and pass `&Config` to the functions that need it. That is easier to test, in both languages.

***

## Top 10 Habits to Build

1. **Use `match` on enums instead of `isinstance()`.** Add a variant, and the compiler lists every place to update ([Ch. 8](ch08-enums-and-pattern-matching.md)).
2. **Let the compiler guide you.** Read the whole error message. It often contains the fix.
3. **Prefer `&str` over `String` in parameters.** A literal works as it is, and a `String` works as `&my_string`.
4. **Use iterators instead of index loops.** `for item in &items` cannot go out of bounds.
5. **Embrace `Option` and `Result`.** Use `?`, `map` and `unwrap_or_else` before `.unwrap()` ([Ch. 10](ch10-error-handling.md)).
6. **Derive traits.** `#[derive(Debug, Clone, PartialEq)]` suits most data structs and makes them easy to test.
7. **Run `cargo clippy` every day.** It teaches idioms while you work.
8. **Don't fight the borrow checker.** If you keep losing, change who owns the data ([Ch. 6](ch06-ownership-and-borrowing.md)).
9. **Use enums for states.** Not a string and three booleans that can contradict each other.
10. **Clone first, optimize later.** A `.clone()` while learning is fine. Remove it when profiling shows a need.

Habit 9 deserves an example. Here a connection *cannot* have a session while it is closed:

```python
# Python — one class per state, joined in a union
from dataclasses import dataclass


@dataclass(frozen=True)
class Closed:
    pass


@dataclass(frozen=True)
class Open:
    session: int


type Connection = Closed | Open


def describe(connection: Connection) -> str:
    match connection:
        case Closed():
            return "closed"
        case Open(session):
            return f"open, session {session}"


print(describe(Open(7)))  # open, session 7
```

```rust
// Rust — one enum, the data sits inside the variant
enum Connection {
    Closed,
    Open { session: u32 },
}

fn describe(connection: &Connection) -> String {
    match connection {
        Connection::Closed => "closed".to_string(),
        Connection::Open { session } => format!("open, session {session}"),
    }
}

println!("{}", describe(&Connection::Open { session: 7 }));   // open, session 7
println!("{}", describe(&Connection::Closed));                // closed
```

***

## Common Pitfalls and Solutions

| Mistake | Why it hurts | Fix |
|---------|-----|-----|
| `.unwrap()` everywhere | Panics at run time | `?` or `match` |
| `String` parameters | Callers must give it away or clone | `&str` |
| `for i in 0..items.len()` | Extra checks, easy to get wrong | `for item in &items` |
| `""` or `-1` for "not found" | The caller can forget to check | `Option<T>` |
| `.clone()` to silence every error | Hides unclear ownership | Borrow, or move once |
| Giant `main()` | Hard to test | Move the logic to `lib.rs` |
| `Rc<RefCell<T>>` as a first idea | Moves borrow errors to run time | One owner, pass `&mut` ([Ch. 15](ch15-lifetimes-and-smart-pointers.md)) |

### Pitfall 1: Changing a List While Looping

Python lets you append to a list while you loop over it, and may never stop. Rust refuses:

```rust,compile_fail,E0502
let mut items = vec![1, 2, 3, 4, 5];
for item in &items {
    if *item > 3 {
        items.push(*item * 2);      // ❌ items is borrowed by the loop
    }
}
```

Collect the changes first, then apply them. To *remove* items, use `retain`:

```rust
let mut items = vec![1, 2, 3, 4, 5];
let extra: Vec<i32> = items.iter().filter(|x| **x > 3).map(|x| x * 2).collect();
items.extend(extra);
println!("{items:?}");              // [1, 2, 3, 4, 5, 8, 10]

let mut numbers = vec![1, 2, 3, 4, 5];
numbers.retain(|n| n % 2 == 1);     // Keep the odd ones
println!("{numbers:?}");            // [1, 3, 5]
```

### Pitfall 2: "Where's My REPL?"

Rust has no official REPL. These come close:

- The [Rust Playground](https://play.rust-lang.org/) for a quick experiment in the browser.
- `evcxr`, a community REPL (`cargo install evcxr_repl`).
- A small test with `dbg!`, run with `cargo test playground -- --nocapture`. Without `--nocapture`, Cargo hides the output of passing tests.

```rust
let words: Vec<String> = "hello world".split(' ').map(|w| w.to_uppercase()).collect();
dbg!(&words);        // Prints the file, the line, the expression and its value
```

***

## `cargo clippy` Beside `ruff`

| Task | Python | Rust |
|---|---|---|
| Lint | `uv run ruff check` | `cargo clippy` |
| Fix what is safe to fix | `uv run ruff check --fix` | `cargo clippy --fix` |
| Format | `uv run ruff format` | `cargo fmt` |
| Check types | `uv run ty check` | `cargo check` |
| Fail the CI build on a warning | `uv run ruff check` | `cargo clippy --all-targets -- -D warnings` |
| Silence one finding | `# noqa: F401` | `#[expect(clippy::too_many_arguments)]` |

`#[expect]` is better than `#[allow]`: it warns you when the finding is gone and the line is no longer needed.

You can choose rules per project, much like `[tool.ruff.lint]` in `pyproject.toml`:

```toml
# Cargo.toml
[lints.clippy]
unwrap_used = "warn"      # Tell me about every .unwrap()
dbg_macro = "warn"        # ...and about every forgotten dbg!()
```

Clippy knows Python habits well. It suggests the second line for the first in each pair:

```rust
let items = vec![1, 2, 3];

let empty = items.len() == 0;       // clippy: len_zero
let empty = items.is_empty();

for i in 0..items.len() { println!("{}", items[i]); }     // clippy: needless_range_loop
for item in &items { println!("{item}"); }
# let _ = empty;
```

***

## Exercises

<details>
<summary><strong>🏋️ Exercise: Code Review Checklist</strong> (click to expand)</summary>

**Challenge**: A Python developer wrote this Rust code. It works. Find five improvements:

```rust
fn get_name(names: Vec<String>, index: i32) -> String {
    if index >= 0 && (index as usize) < names.len() {
        return names[index as usize].clone();
    } else {
        return String::from("");
    }
}

fn main() {
    let mut result = String::from("");
    let names = vec!["Alice".to_string(), "Bob".to_string()];
    result = get_name(names.clone(), 0);
    println!("{}", result);
}
```

<details>
<summary>🔑 Solution</summary>

1. Take `&[String]`, not `Vec<String>`: the function only looks.
2. Use `usize` for the index, so it cannot be negative.
3. Return `Option<&str>` instead of an empty string.
4. Use `.get()` instead of checking the bounds by hand.
5. Pass a reference in `main`, so there is nothing to clone.

```rust
fn get_name(names: &[String], index: usize) -> Option<&str> {
    names.get(index).map(|name| name.as_str())
}

fn main() {
    let names = vec!["Alice".to_string(), "Bob".to_string()];
    match get_name(&names, 0) {
        Some(name) => println!("{name}"),     // Alice
        None => println!("Not found"),
    }
}
```

Bonus: the tools find two more. `cargo clippy` flags the needless `return`s, and the compiler warns that the first value of `result` is never read.

**Key takeaway**: Borrow when you only look, and let the return type say "maybe nothing".

</details>
</details>

***
