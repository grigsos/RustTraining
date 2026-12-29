## Rust Tests vs pytest

> **What you'll learn:** `#[test]` vs `def test_...`, the assert macros, testing errors and panics, unit tests vs the `tests/` folder,
> Rust's answers to fixtures, `parametrize` and `Mock`, doc tests, and the `cargo test` flags you will use every day.
>
> **Difficulty:** 🟢 Beginner

In Python you add pytest first (`uv add --dev pytest`). In Rust the test runner comes with Cargo: write a function,
put `#[test]` above it, and run `cargo test`.

### Your First Test
```python
# Python — test_calculator.py
import pytest

from calculator import add, divide


def test_add() -> None:
    assert add(2, 3) == 5


def test_divide() -> None:
    assert divide(10, 2) == 5.0


def test_divide_by_zero() -> None:
    with pytest.raises(ZeroDivisionError):
        divide(1, 0)
```

```rust
// Rust — src/calculator.rs (the tests live in the SAME file!)
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Division by zero".to_string())
    } else {
        Ok(a / b)
    }
}

#[cfg(test)]                   // Compile this module only for `cargo test`
mod tests {
    use super::*;              // Import everything from the parent module

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn divides() {
        assert_eq!(divide(10.0, 2.0), Ok(5.0));
    }

    #[test]
    fn divide_by_zero_is_an_error() {
        assert!(divide(1.0, 0.0).is_err());
    }
}
```

```text
running 3 tests
test calculator::tests::adds_two_numbers ... ok
test calculator::tests::divide_by_zero_is_an_error ... ok
test calculator::tests::divides ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Three things are different from pytest:

- **The attribute makes it a test, not the name.** pytest looks for `test_...`. Rust looks for `#[test]`, so you can use any name.
- **`mod tests` is an ordinary module** (see [Ch. 11](ch11-crates-and-modules.md)). It is a child of your code, so it can see private functions too.
- **`#[cfg(test)]` keeps the tests out of your program.** `cargo build` skips the whole module.

> **⚠️ Watch out**: If you forget `#[test]`, the function does not run. The compiler helps: it warns that the function is never used.

***

## Assert Macros and Messages

pytest rewrites the plain `assert` so that it can show you both values. Rust has a separate macro for that.

```python
# Python — test_total.py (one assert for everything)
def test_total() -> None:
    total = sum([5, 10])
    assert total == 15
    assert total != 0
    assert total > 10, f"total was {total}"
```

```rust
// Rust — src/asserts.rs
#[test]
fn total() {
    let total: i32 = [5, 10].iter().sum();
    assert_eq!(total, 15);
    assert_ne!(total, 0);
    assert!(total > 10, "total was {total}");   // Message: same as format!
}
```

When `assert_eq!` fails, it prints both sides. This is what you see if you write 16 instead of 15:

```text
assertion `left == right` failed
  left: 15
 right: 16
```

`assert!(total == 16)` only prints `assertion failed: total == 16`, without the value. So use `assert_eq!` whenever you compare.

> **⚠️ Watch out**: `assert_eq!` needs to compare your values and print them. For your own types, add `#[derive(Debug, PartialEq)]`.

Floats are as tricky as in Python: `0.1 + 0.2` is not `0.3`. There is no `pytest.approx` in the standard library, so compare the distance:
`assert!((x - 0.3).abs() < 1e-9)`.

***

## Testing Errors and Panics

A Python exception can mean two things in Rust ([Ch. 10](ch10-error-handling.md)): an expected failure is an `Err`,
and a bug is a panic. You test them in different ways.

```python
# Python — test_age.py
import pytest


def parse_age(text: str) -> int:
    age = int(text)
    if age > 150:
        raise ValueError(f"too old: {age}")
    return age


def test_too_old() -> None:
    with pytest.raises(ValueError, match="too old"):
        parse_age("200")
```

```rust
// Rust — src/age.rs
#[derive(Debug, PartialEq)]
pub enum AgeError {
    NotANumber,
    TooOld(u32),
}

pub fn parse_age(text: &str) -> Result<u32, AgeError> {
    let age: u32 = text.parse().map_err(|_| AgeError::NotANumber)?;
    if age > 150 {
        return Err(AgeError::TooOld(age));
    }
    Ok(age)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn too_old() {
        assert_eq!(parse_age("200"), Err(AgeError::TooOld(200)));       // The exact error
    }

    #[test]
    fn too_old_any_age() {
        assert!(matches!(parse_age("999"), Err(AgeError::TooOld(_))));  // Only the variant
    }

    #[test]
    fn good_ages_add_up() -> Result<(), AgeError> {   // A test may return a Result...
        let total = parse_age("30")? + parse_age("12")?;   // ...so you can use `?`
        assert_eq!(total, 42);
        Ok(())
    }
}
```

`matches!` is also the way to go when the error type has no `PartialEq`, like `std::io::Error`.
A test that returns a `Result` fails when it returns an `Err`.

For code that should *panic*, there is `#[should_panic]`:

```rust
// Rust — src/panics.rs
#[test]
#[should_panic(expected = "out of bounds")]   // Part of the panic message
fn index_too_big() {
    let v = vec![1, 2, 3];
    let i = v.len() + 5;
    let _ = v[i];
}
```

> **Key insight**: `#[should_panic]` is not `pytest.raises`. Most Python exceptions become a `Result`, so test the `Err`.
> Keep `#[should_panic]` for bugs, and always give it `expected`. Without it, *any* panic makes the test pass, also the wrong one.

***

## Unit Tests vs the `tests/` Folder

Python projects usually have one `tests/` folder. Rust has two places, and they have different jobs.

```text
shop/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   └── calculator.rs     # Unit tests inside, in `mod tests`
└── tests/
    ├── common/
    │   └── mod.rs        # Shared helpers (like conftest.py)
    └── checkout.rs       # Integration tests
```

```rust,ignore
// Rust — tests/checkout.rs
mod common;                                // Loads tests/common/mod.rs

use shop::calculator::{add, divide};       // `shop` = the name in Cargo.toml

#[test]
fn average_of_two_prices() {
    let (a, b) = common::two_prices();
    assert_eq!(divide(f64::from(add(a, b)), 2.0), Ok(15.0));
}
```

```rust,ignore
// Rust — tests/common/mod.rs
pub fn two_prices() -> (i32, i32) {
    (10, 20)
}
```

| | Unit tests | Integration tests |
|---|---|---|
| Where | `mod tests` in the source file | A file in `tests/` |
| Can see | Everything, also private items | Only `pub` items |
| Good for | Small details, edge cases | Using your crate as a customer would |
| `#[cfg(test)]` | Yes | Not needed |

> **💡 Tip**: Shared helpers go in `tests/common/mod.rs`, not `tests/common.rs`. Cargo treats every file directly in `tests/` as a separate test program.

<!-- -->

> **⚠️ Watch out**: Tests in `tests/` can only import a *library*. If your project has only a `main.rs`, move the logic to `src/lib.rs`
> and keep `main.rs` small.

***

## Fixtures: Helper Functions and Drop

A pytest fixture does two jobs: it prepares something, and it cleans up after `yield`.
In Rust, a normal function prepares, and `Drop` ([Ch. 15](ch15-lifetimes-and-smart-pointers.md)) cleans up when the value goes out of scope.

```python
# Python — test_files.py
import shutil
import tempfile
from collections.abc import Iterator
from pathlib import Path

import pytest


@pytest.fixture
def numbers() -> list[int]:
    return [1, 2, 3, 4, 5]


@pytest.fixture
def folder() -> Iterator[Path]:
    path = Path(tempfile.mkdtemp())
    yield path                       # The test runs here
    shutil.rmtree(path)              # Clean up


def test_sum(numbers: list[int]) -> None:
    assert sum(numbers) == 15


def test_write(folder: Path) -> None:
    file = folder / "note.txt"
    file.write_text("hello")
    assert file.read_text() == "hello"
```

```rust
// Rust — src/files.rs
#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    fn numbers() -> Vec<i32> {           // A fixture is just a function
        vec![1, 2, 3, 4, 5]
    }

    struct TestFolder {
        path: PathBuf,
    }

    impl TestFolder {
        fn new(name: &str) -> Self {     // Setup
            let path = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            TestFolder { path }
        }
    }

    impl Drop for TestFolder {           // Clean up
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn sum() {
        assert_eq!(numbers().iter().sum::<i32>(), 15);
    }

    #[test]
    fn write() {
        let folder = TestFolder::new("write");   // Not `let _ =`: that drops it right away
        let file = folder.path.join("note.txt");
        fs::write(&file, "hello").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "hello");
    }                                            // drop() runs here, also when an assert fails
}
```

`unwrap()` is fine in tests: a panic is a failed test, which is what you want.

> **💡 Tip**: For temporary folders you don't have to write this yourself. `cargo add --dev tempfile` gives you `tempfile::tempdir()`,
> which works the same way. `--dev` puts it under `[dev-dependencies]`, like `uv add --dev`.

***

## Parametrize: a Loop or `rstest`

The simple way needs no crate. Put the cases in an array and loop over them:

```python
# Python — test_add_cases.py
import pytest

from calculator import add


@pytest.mark.parametrize(("a", "b", "expected"), [(1, 2, 3), (0, 0, 0), (-1, -1, -2)])
def test_add(a: int, b: int, expected: int) -> None:
    assert add(a, b) == expected
```

```rust
// Rust — src/cases.rs
# fn add(a: i32, b: i32) -> i32 { a + b }
#[test]
fn add_cases() {
    let cases = [(1, 2, 3), (0, 0, 0), (-1, -1, -2)];
    for (a, b, expected) in cases {
        assert_eq!(add(a, b), expected, "case: {a} + {b}");   // The message says which case failed
    }
}
```

The loop is one test, so it stops at the first case that fails. If you want one test per case, as in pytest,
use the `rstest` crate (`cargo add --dev rstest`). It has fixtures too:

```rust,ignore
// Rust — src/with_rstest.rs
#[cfg(test)]
mod tests {
    use crate::calculator::add;
    use rstest::{fixture, rstest};

    #[rstest]
    #[case(1, 2, 3)]
    #[case(0, 0, 0)]
    #[case(-1, -1, -2)]
    fn adds(#[case] a: i32, #[case] b: i32, #[case] expected: i32) {
        assert_eq!(add(a, b), expected);
    }

    #[fixture]
    fn numbers() -> Vec<i32> {
        vec![1, 2, 3, 4, 5]
    }

    #[rstest]
    fn sums(numbers: Vec<i32>) {          // Filled in by name, like pytest
        assert_eq!(numbers.iter().sum::<i32>(), 15);
    }
}
```

***

## Doc Tests

Python has `doctest`, but you have to switch it on. In Rust, `cargo test` runs the examples in a library's documentation by default.

```python
# Python — price.py (run with: uv run pytest --doctest-modules price.py)
def to_cents(euros: int, cents: int) -> int:
    """Convert a price to cents.

    >>> to_cents(2, 50)
    250
    """
    return euros * 100 + cents
```

```rust
// Rust — src/price.rs
/// Convert a price to cents.
///
/// ```
/// use shop::price::to_cents;
///
/// assert_eq!(to_cents(2, 50), 250);
/// ```
pub fn to_cents(euros: u32, cents: u32) -> u32 {
    euros * 100 + cents
}
```

The example is a small program that uses your crate from outside, so it needs the `use` line and sees only `pub` items.
The same text appears on the page that `cargo doc --open` builds.

> **Key insight**: If you change the function and forget the example, the test fails. So the examples in your docs keep working.

***

## Mocking: Start with a Fake

In Python you can replace anything while the program runs. Rust has no `patch`.
Instead, your function asks for a trait ([Ch. 12](ch12-traits-and-generics.md)), and the test passes in another type that has it.

```python
# Python — test_greeting.py
from typing import Protocol
from unittest.mock import Mock


class UserStore(Protocol):
    def get_name(self, user_id: int) -> str | None: ...


def greeting(db: UserStore, user_id: int) -> str:
    name = db.get_name(user_id)
    return f"Hello, {name}!" if name else "Who are you?"


def test_greeting() -> None:
    db = Mock()
    db.get_name.return_value = "Alice"

    assert greeting(db, 1) == "Hello, Alice!"
    db.get_name.assert_called_once_with(1)
```

```rust
// Rust — src/greeting.rs
pub trait UserStore {
    fn get_name(&self, id: u32) -> Option<String>;
}

pub fn greeting(db: &impl UserStore, id: u32) -> String {
    match db.get_name(id) {
        Some(name) => format!("Hello, {name}!"),
        None => "Who are you?".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeStore;                    // No database, no crate, no magic

    impl UserStore for FakeStore {
        fn get_name(&self, id: u32) -> Option<String> {
            if id == 1 { Some("Alice".to_string()) } else { None }
        }
    }

    #[test]
    fn known_user() {
        assert_eq!(greeting(&FakeStore, 1), "Hello, Alice!");
    }

    #[test]
    fn unknown_user() {
        assert_eq!(greeting(&FakeStore, 99), "Who are you?");
    }
}
```

In the real program, a `PostgresStore` implements the same trait. A fake like this is enough for most tests.

### When You Need More: `mockall`

If a trait has many methods, or you want to check *how* it was called, let the `mockall` crate write the fake
(`cargo add --dev mockall`):

```rust,ignore
// Rust — src/with_mockall.rs
#[cfg_attr(test, mockall::automock)]     // Only in tests: generate MockUserStore
pub trait UserStore {
    fn get_name(&self, id: u32) -> Option<String>;
}

pub fn greeting(db: &impl UserStore, id: u32) -> String {
    db.get_name(id).map_or("Who are you?".to_string(), |name| format!("Hello, {name}!"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockall::predicate::eq;

    #[test]
    fn asks_the_store_once() {
        let mut db = MockUserStore::new();
        db.expect_get_name()
            .with(eq(1))                             // Like assert_called_with(1)
            .times(1)                                // Like assert_called_once
            .returning(|_| Some("Alice".to_string()));

        assert_eq!(greeting(&db, 1), "Hello, Alice!");
    }                                                // Too few calls? The test fails here, on drop
}
```

`cfg_attr(test, ...)` means "add this attribute only when testing". You need it because a dev-dependency does not exist in a normal build.

***

## Running Tests Every Day

```bash
# Python
uv run pytest                          # Run all tests
uv run pytest -k add                   # Only tests with "add" in the name
uv run pytest tests/test_checkout.py   # One file
uv run pytest -s                       # Show print() output
```

```bash
# Rust
cargo test                          # Run all tests, doc tests too
cargo test add                      # Only tests with "add" in the name
cargo test --test checkout          # One file: tests/checkout.rs
cargo test --lib                    # Only the unit tests of the library
cargo test --doc                    # Only the doc tests
cargo test -- --nocapture           # Show println! output
cargo test -- --ignored             # Only tests marked #[ignore]
cargo test -- --test-threads=1      # One test at a time
```

Flags before `--` are for Cargo, flags after it are for the test program.

> **⚠️ Watch out**: Inside one test program, Rust runs the tests at the same time, in several threads. pytest runs them one by one, unless you add a plugin.
> So two tests must not write to the same file. Give each test its own, as `TestFolder::new("write")` does above.

### Testing Quick Reference

| pytest | Rust | Notes |
|--------|------|-------|
| `assert x == y` | `assert_eq!(x, y)` | Shows both values |
| `assert x != y` | `assert_ne!(x, y)` | |
| `assert condition, "msg"` | `assert!(condition, "msg")` | |
| `pytest.raises(E)` | `assert!(matches!(r, Err(...)))` or `r.is_err()` | For expected errors |
| — | `#[should_panic(expected = "...")]` | For bugs that panic |
| `@pytest.fixture` | Helper function, `Drop` to clean up | Or `rstest` |
| `@pytest.mark.parametrize` | Loop over an array | Or `rstest` |
| `conftest.py` | `tests/common/mod.rs` | Shared helpers |
| `@pytest.mark.skip` | `#[ignore = "reason"]` | Run them with `-- --ignored` |
| `tmp_path` | `tempfile` crate | |
| `Mock()` | A fake that implements the trait | Or `mockall` |

> 📌 **See also**: [Ch. 10 — Error Handling](ch10-error-handling.md) for `Result` and when to panic,
> and [Ch. 12 — Traits and Generics](ch12-traits-and-generics.md) for `&impl Trait`.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Catch the Missing Cent</strong> (click to expand)</summary>

**Challenge**: `split_bill` divides a bill, in cents, over a group of friends. It compiles, but it has two bugs.

```rust
pub fn split_bill(total: u32, people: u32) -> Result<Vec<u32>, String> {
    let share = total / people;
    Ok(vec![share; people as usize])     // `people` copies of `share`
}
```

1. Write a test that splits several bills and checks that the shares add up to the total. Use a loop with a message.
2. Write a test which says that 0 people gives an `Err`.
3. Run `cargo test` and watch both fail. Then fix the function: the first friends pay one cent more.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — src/bill.rs
pub fn split_bill(total: u32, people: u32) -> Result<Vec<u32>, String> {
    if people == 0 {
        return Err("nobody to pay the bill".to_string());
    }
    let share = total / people;
    let left_over = total % people;      // Cents that do not divide evenly
    Ok((0..people)
        .map(|i| if i < left_over { share + 1 } else { share })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_add_up_to_the_total() {
        for (total, people) in [(900, 3), (1000, 3), (1, 2), (0, 4)] {
            let shares = split_bill(total, people).unwrap();
            assert_eq!(shares.iter().sum::<u32>(), total, "{total} cents, {people} people");
        }
    }

    #[test]
    fn first_friends_pay_more() {
        assert_eq!(split_bill(1000, 3), Ok(vec![334, 333, 333]));
    }

    #[test]
    fn nobody_is_an_error() {
        assert!(split_bill(1000, 0).is_err());
    }
}
```

With the old function, the first test reports `left: 999`, `right: 1000` and the message `1000 cents, 3 people`.
The last one panics with `attempt to divide by zero`.

**Key takeaway**: Test a rule ("the shares add up") and not only one example. A bill of 900 for 3 people passes with the bug still inside.

</details>
</details>

***
