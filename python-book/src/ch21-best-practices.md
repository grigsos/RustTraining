## Migrating a Python Project

> **What you'll learn:** When Rust is worth it and when it is not, how to find the hot spot before you write any Rust,
> a step-by-step path with PyO3, how your Python tests keep both versions honest, a case study you can build,
> plus a learning path and the complete Python→Rust "Rosetta Stone" table.
>
> **Difficulty:** 🟡 Intermediate

You rarely need to rewrite a whole application. Most programs spend most of their time in a small part of the
code. Move that part to Rust, keep the rest in Python, and stop when it is fast enough.

***

## Should You Migrate?

| Situation | Advice | Why |
|---|---|---|
| Your own Python loops use the CPU for a long time | 🦀 Good candidate | This is where compiled code helps most |
| You parse or transform large files, record by record | 🦀 Good candidate | Lots of small Python objects are created |
| You need one binary without a Python install | 🦀 Consider a full Rust program | `cargo build --release` gives you one file |
| The program waits for a database or a web service | 🐍 Keep Python | Rust waits just as long |
| The time is spent inside NumPy, Polars or Pillow | 🐍 Keep Python | That code is compiled already |
| The rules change every week | 🐍 Keep Python for now | Quick changes matter more than speed |
| A better algorithm or an index would fix it | 🐍 Fix that first | Cheaper, and you would need it in Rust too |
| Nobody else on the team reads Rust | ⚠️ Talk first | Somebody has to maintain it |

> **Key insight**: Keep Python for orchestration, use Rust for computation.

***

## Incremental Adoption Strategy

```mermaid
flowchart TB
    A["1️⃣ Profile Python<br/>(find the hot spot)"] --> B["2️⃣ Pin the behaviour<br/>(tests on the Python version)"]
    B --> C["3️⃣ Write a Rust extension<br/>(PyO3 + maturin)"]
    C --> D["4️⃣ Run the same tests<br/>on both versions"]
    D --> E["5️⃣ Switch, then measure again"]
    E --> F{"Fast enough?"}
    F -->|Yes| G["Stop: hybrid 🐍+🦀"]
    F -->|No| A
    style A fill:#ffeeba
    style B fill:#fff3cd
    style C fill:#d4edda
    style D fill:#d4edda
    style E fill:#d4edda
    style G fill:#c3e6cb
```

### Step 1: Find the Hot Spot

Don't guess. A profiler shows where the time goes:

```bash
# Python 3.15+: the built-in sampling profiler
uv run python -m profiling.sampling run main.py

# Older versions: cProfile, sorted by total time in each function
uv run python -m cProfile -s tottime main.py
```

Look for a function that takes a large share of the time **and** has a clean edge: simple values go in, simple
values come out. Numbers, strings, lists and dicts cross the bridge easily. A database session or a web
request does not.

The share also sets a limit. If a function takes 80% of the run time, then even an infinitely fast
version leaves you with the other 20%, so the program can become at most 5 times faster:

```python
# Python — the best possible gain (Amdahl's law)
def best_speedup(share: float, factor: float) -> float:
    """Speedup of the whole program if `share` of it runs `factor` times faster."""
    return 1 / ((1 - share) + share / factor)


print(f"{best_speedup(0.80, 20):.1f}")  # 4.2
print(f"{best_speedup(0.10, 20):.1f}")  # 1.1  (not worth a rewrite)
```

### Step 2: Pin the Behaviour with Tests

Before you write any Rust, write tests for the Python function. Include the ugly cases: an empty file, a bad
number, a missing column. These tests are your safety net. They don't care which language the function is written in.

### Step 3: Write the Rust Extension

[Ch. 19](ch19-unsafe-rust-and-ffi.md) shows the project setup, the conversions and the type stubs. Two rules keep an extension healthy:

- **Keep the logic free of PyO3.** Put it in ordinary Rust functions, and let a thin `#[pyfunction]` call them. Then `cargo test` works without Python.
- **Cross the bridge rarely.** One call with a file name or a whole list is good. One call per row is not.

### Step 4: Run Both Versions

Keep the Python version and run the same tests against both. If you can, also compare them on a
copy of real data, because real data has cases you did not think of.

### Step 5: Switch, Measure, Decide

Change the import, then measure the *whole* program again, with a release build. Keep the old version for a
while so that you can switch back. Then go back to step 1, or stop. Stopping is a good result.

***

## 💼 Case Study: Totals from a Transaction File

> This is an **illustrative** example, not a report about a real company. The code is complete, so you can build it and
> measure on your own data.

A nightly job reads a large CSV file of card transactions and adds up the amount per category. The profiler points
at one function, `totals_by_category`. It takes a path and returns a small dict: a clean edge.

### The Python Version

```python
# Python — transactions.py
import csv
from collections import Counter

RULES = (("amazon", "shopping"), ("uber", "transport"), ("starbucks", "food"))


def categorize(merchant: str) -> str:
    name = merchant.lower()
    return next((category for word, category in RULES if word in name), "other")


def parse_cents(text: str) -> int:
    """Turn "12.5" into 1250, without floats."""
    whole, _, fraction = text.partition(".")
    digits = whole + fraction
    if not whole or len(fraction) > 2 or not (digits.isascii() and digits.isdigit()):
        raise ValueError(f"invalid amount: {text}")
    return int(whole) * 100 + int(fraction.ljust(2, "0"))


def totals_by_category(path: str) -> dict[str, int]:
    totals: Counter[str] = Counter()
    with open(path, newline="", encoding="utf-8") as file:
        for row in csv.DictReader(file):
            totals[categorize(row["merchant"])] += parse_cents(row["amount"])
    return dict(totals)
```

### The Rust Logic

No PyO3 here, only things you know: `serde` for the rows, `anyhow` for the errors, and the entry API.

```rust
// Rust — fast_totals/src/totals.rs
use std::collections::HashMap;
use std::io::Read;

use anyhow::{Context, Result};
use serde::Deserialize;

const RULES: [(&str, &str); 3] =
    [("amazon", "shopping"), ("uber", "transport"), ("starbucks", "food")];

#[derive(Deserialize)]
struct Transaction {                    // Columns are matched by name, like DictReader
    merchant: String,
    amount: String,
}

fn categorize(merchant: &str) -> &'static str {
    let name = merchant.to_lowercase();
    RULES
        .iter()
        .find(|(word, _)| name.contains(word))
        .map_or("other", |(_, category)| category)
}

fn parse_cents(text: &str) -> Option<i64> {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let digits_only = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || fraction.len() > 2 || !digits_only(whole) || !digits_only(fraction) {
        return None;
    }
    let cents: i64 = format!("{fraction:0<2}").parse().ok()?;       // "5" → "50"
    whole.parse::<i64>().ok()?.checked_mul(100)?.checked_add(cents) // None if too big
}

pub fn totals_by_category(input: impl Read) -> Result<HashMap<&'static str, i64>> {
    let mut totals = HashMap::new();
    for row in csv::Reader::from_reader(input).deserialize() {
        let row: Transaction = row?;
        let cents = parse_cents(&row.amount)
            .with_context(|| format!("invalid amount: {}", row.amount))?;
        *totals.entry(categorize(&row.merchant)).or_insert(0) += cents;
    }
    Ok(totals)
}
# let data = "merchant,amount\nAmazon EU,12.50\nUBER trip,8\nAmazon,0.5\nBakery,3.20\n";
# let totals = totals_by_category(data.as_bytes()).unwrap();
# assert_eq!(totals, HashMap::from([("shopping", 1300), ("transport", 800), ("other", 320)]));
# assert!(totals_by_category("merchant,amount\nUber,-1\n".as_bytes()).is_err());
# assert_eq!((parse_cents("5."), parse_cents(".5"), parse_cents("1.234")), (Some(500), None, None));
```

The function accepts anything that implements `Read`. The extension passes a file, and a Rust test can pass
`"merchant,amount\n...".as_bytes()`.

### The Bridge

```rust,ignore
// Rust — fast_totals/src/lib.rs
mod totals;

use std::collections::HashMap;
use std::fs::File;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// Add up the amounts (in cents) per category.
#[pyfunction]
fn totals_by_category(path: &str) -> PyResult<HashMap<&'static str, i64>> {
    let file = File::open(path)?;                                  // FileNotFoundError, ...
    totals::totals_by_category(file).map_err(|e| PyValueError::new_err(e.to_string()))
}

#[pymodule]
mod _core {
    #[pymodule_export]
    use super::totals_by_category;
}
```

The setup follows [Ch. 19](ch19-unsafe-rust-and-ffi.md), started inside your existing project:

```bash
uv init --lib --build-backend maturin fast_totals
cd fast_totals
cargo add pyo3@0.30 anyhow csv
cargo add serde --features derive
cd ..
uv add ./fast_totals
uv add --dev pytest
```

As in Ch. 19, simplify the `pyo3` line in `fast_totals/Cargo.toml` to `pyo3 = "0.30"`. Then export the function from `fast_totals/src/fast_totals/__init__.py`, and describe it in `_core.pyi`:

```python
# fast_totals/src/fast_totals/_core.pyi
def totals_by_category(path: str) -> dict[str, int]: ...
```

### One Set of Tests, Two Versions

`parametrize` runs every test twice, once per implementation:

```python
# Python — test_totals.py
from collections.abc import Callable
from pathlib import Path

import pytest

import fast_totals
import transactions

type Totals = Callable[[str], dict[str, int]]

both = pytest.mark.parametrize(
    "totals",
    [transactions.totals_by_category, fast_totals.totals_by_category],
    ids=["python", "rust"],
)


@both
def test_adds_up_per_category(totals: Totals, tmp_path: Path) -> None:
    file = tmp_path / "data.csv"
    file.write_text("merchant,amount\nAmazon EU,12.50\nUBER trip,8\nAmazon,0.5\n", encoding="utf-8")
    assert totals(str(file)) == {"shopping": 1300, "transport": 800}


@both
@pytest.mark.parametrize("amount", ["-1", "abc", "1.234", ""])
def test_rejects_bad_amounts(totals: Totals, tmp_path: Path, amount: str) -> None:
    file = tmp_path / "data.csv"
    file.write_text(f"merchant,amount\nUber,{amount}\n", encoding="utf-8")
    with pytest.raises(ValueError, match="invalid amount"):
        totals(str(file))


@both
def test_missing_file(totals: Totals) -> None:
    with pytest.raises(FileNotFoundError):
        totals("missing.csv")
```

```bash
uv run python -m pytest
```

### Where the Two Still Differ

"The same behaviour" is a decision, not something you get for free. Look for differences like these:

| Case | Python version | Rust version |
|---|---|---|
| Column `amount` is missing | `KeyError` | `ValueError` |
| A row has an extra column | Accepted | `ValueError` |
| A total larger than an `i64` | Works, ints have no limit | Overflow: a panic in debug, wraps in release |
| Order of the result | First seen | Different every run |

For each one, choose: accept it and write it down, or add a test and make both versions agree.

### The Switch

```python
# Python — before
from transactions import totals_by_category

print(totals_by_category("data.csv"))
```

```python
# Python — after: only the import changes
from fast_totals import totals_by_category

print(totals_by_category("data.csv"))
```

Now measure with your own file, as in Ch. 19. Use the same input for both, repeat the run a few times, and write down the machine and
the versions. That is the only number that matters for your project.

> **Key insight**: The function returns a handful of totals, not millions of rows. All the small objects stay in Rust. An extension that returns every row as a dict spends much of its time building Python objects.

***

## Learning Path and Resources

| When | Chapters | Build something |
|---|---|---|
| Week 1-2: first steps | 1-5 | Turn five small Python scripts into Rust. Get used to `cargo check`, `test` and `clippy` |
| Week 3-4: thinking in Rust | 6-11 | Rewrite a data processing script. Read every compiler error to the end |
| Month 2: abstractions | 12-16 | A command-line tool with `clap` and `serde`, with tests |
| Month 3: both worlds | 17-21 | Move one hot spot of a Python project to Rust with PyO3 |
| After that | 22 | The [capstone project](ch22-capstone-project.md), then a small web service with `axum` |

These are rough guides. Ownership takes most people the longest, so don't worry if weeks 3-4 become 5-6.

### Recommended Resources

- **The Rust Book**: <https://doc.rust-lang.org/book/> (official, excellent)
- **Rust by Example**: <https://doc.rust-lang.org/rust-by-example/> (learn by doing)
- **Rustlings**: <https://rustlings.rust-lang.org/> (small exercises)
- **Rust Playground**: <https://play.rust-lang.org/> (online compiler)
- **PyO3 Guide**: <https://pyo3.rs/> (Python ↔ Rust bridge)
- **Comprehensive Rust** (Google): <https://google.github.io/comprehensive-rust/>
- **This Week in Rust**: <https://this-week-in-rust.org/> (newsletter)

### Python → Rust Rosetta Stone

| Python | Rust | Chapter |
|--------|------|---------|
| `int`, `float`, `bool` | `i32`/`i64`/..., `f64`, `bool` | [3](ch03-built-in-types-and-variables.md) |
| `str` | `String` / `&str` | [4](ch04-strings-and-printing.md) |
| f-string | `format!("{name}")` | [4](ch04-strings-and-printing.md) |
| `x if ok else y` | `if ok { x } else { y }` | [5](ch05-control-flow.md) |
| `copy.deepcopy(x)` | `x.clone()` | [6](ch06-ownership-and-borrowing.md) |
| `class` | `struct` + `impl` | [7](ch07-structs-and-methods.md) |
| `@dataclass` | `#[derive(...)]` | [7](ch07-structs-and-methods.md) |
| `Enum`, `A \| B` | `enum` | [8](ch08-enums-and-pattern-matching.md) |
| `T \| None` | `Option<T>` | [8](ch08-enums-and-pattern-matching.md) |
| `match` | `match` (must be exhaustive) | [8](ch08-enums-and-pattern-matching.md) |
| `list` | `Vec<T>` | [9](ch09-data-structures-and-collections.md) |
| `tuple` | `(T1, T2, ...)` | [9](ch09-data-structures-and-collections.md) |
| `dict` / `set` | `HashMap<K, V>` / `HashSet<T>` | [9](ch09-data-structures-and-collections.md) |
| `raise` / `try` / `except` | `Result<T, E>` + `?` | [10](ch10-error-handling.md) |
| `uv add` | `cargo add` | [11](ch11-crates-and-modules.md) |
| `pyproject.toml` / `uv.lock` | `Cargo.toml` / `Cargo.lock` | [11](ch11-crates-and-modules.md) |
| `Protocol` | `trait` | [12](ch12-traits-and-generics.md) |
| `def f[T](x: T)` | `fn f<T>(x: T)` | [12](ch12-traits-and-generics.md) |
| `__str__`, `__add__`, ... | `Display`, `Add`, ... | [12](ch12-traits-and-generics.md) |
| `int("42")` | `"42".parse::<i32>()` | [13](ch13-from-and-into-traits.md) |
| pydantic, `json` | `serde`, `serde_json` | [13](ch13-from-and-into-traits.md) |
| `lambda x: x + 1` | `\|x\| x + 1` | [14](ch14-closures-and-iterators.md) |
| List comprehension | `.iter().filter().map().collect()` | [14](ch14-closures-and-iterators.md) |
| Generator with `yield` | `impl Iterator` | [14](ch14-closures-and-iterators.md) |
| Object with several owners | `Rc<T>`, or `Arc<T>` between threads | [15](ch15-lifetimes-and-smart-pointers.md) |
| `pytest` | `cargo test` + `rstest` | [16](ch16-testing.md) |
| `unittest.mock` | A fake, or `mockall` | [16](ch16-testing.md) |
| `threading` | `std::thread` | [17](ch17-concurrency.md) |
| `ProcessPoolExecutor` | `rayon` | [17](ch17-concurrency.md) |
| `asyncio` | `tokio` | [18](ch18-async.md) |
| `with` | Scope and `Drop` | [20](ch20-migration-patterns.md#context-manager--raii-drop) |
| `@decorator` | Wrapper function or macro | [20](ch20-migration-patterns.md#decorator--wrapper-function) |
| `@cache` on a config loader | `LazyLock` | [20](ch20-migration-patterns.md#global-config--lazylock) |

> 📌 **See also**: [Ch. 11 — Crates and Modules](ch11-crates-and-modules.md#essential-crates-for-python-developers) has the table of Python packages and their Rust crates.

***

## Final Thoughts for Python Developers

| What you'll miss from Python | What you'll gain from Rust |
|---|---|
| The REPL and quick experiments | Many bugs found before the program runs |
| Prototypes in an afternoon | No surprise `None`: the type tells you |
| The ML and data science ecosystem | Threads without data races in safe code |
| Short code for small jobs | One binary to deploy |

You don't have to choose a side. Python stays a great tool. Now you have a second one for the places where Python is
too slow, or where a mistake is too expensive.

***

## Exercises

<details>
<summary><strong>🏋️ Exercise: Migration Decision Matrix</strong> (click to expand)</summary>

**Challenge**: You maintain a Python web application with these parts. For each one, decide: **keep Python**,
**PyO3 bridge**, or **full Rust**. Say why, and what you would measure first.

1. Flask route handlers (read the request, return JSON)
2. Thumbnails with Pillow, 10,000 images a day
3. Database queries through SQLAlchemy
4. A nightly job that checks a 2 GB CSV file in a pure Python loop
5. An admin dashboard with Jinja2 templates

<details>
<summary>🔑 Solution</summary>

| Part | Decision | Why |
|---|---|---|
| Route handlers | 🐍 Keep Python | Mostly waiting for other services |
| Thumbnails | 🐍 Keep Python | One image every 9 seconds or so, and Pillow already runs compiled code |
| Database queries | 🐍 Keep Python | The database does the work. Look at the queries and the indexes |
| CSV job | 🦀 PyO3 bridge | Your own loop on the CPU, and a clean edge: path in, result out. Profile it first |
| Admin dashboard | 🐍 Keep Python | Templates, no performance problem |

The CSV job could also become a full Rust program, if nothing else in it needs Python.

**Key takeaway**: The best candidate is CPU-bound code *of your own* with a clean edge. "It handles many items" is not a reason. A profile is.

</details>
</details>

***
