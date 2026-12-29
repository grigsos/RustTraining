## Calling Rust from Python

> **What you'll learn:** Writing Python extensions in Rust with PyO3, maturin and `uv` (the killer feature for Python devs),
> turning Rust errors into Python exceptions, sharing a class, releasing the GIL for long work, type stubs for `ty`,
> and what `unsafe` permits and why it exists.
>
> **Difficulty:** 🔴 Advanced

You don't have to choose between Python and Rust. Keep your Python program, find the one
function that is too slow, and rewrite only that function in Rust. To the rest of your code
it is a normal module: you `import` it and call it.

```mermaid
flowchart LR
    A["Your Python code"] -->|"import, call"| B["PyO3<br/>converts types and errors"]
    B --> C["Your Rust function<br/>(ordinary safe Rust)"]
    C -->|"Ok(value)"| B
    C -->|"Err(e)"| B
    B -->|"return value or exception"| A
    style A fill:#d4edda,stroke:#28a745
    style B fill:#fff3cd,stroke:#ffc107
    style C fill:#d4edda,stroke:#28a745
```

Three tools share the work. **PyO3** is the Rust crate that translates between the two languages.
**maturin** builds the Rust code into a Python package, like `hatchling` does for plain Python.
`uv` creates the project, calls maturin and runs your code.

***

## PyO3: Rust Extensions for Python

### Creating the Project

```bash
uv init --lib --build-backend maturin my_extension
cd my_extension
```

```text
my_extension/
├── Cargo.toml              # The Rust half
├── pyproject.toml          # The Python half
└── src/
    ├── lib.rs              # Your Rust code
    └── my_extension/
        ├── __init__.py     # What Python users import
        ├── _core.pyi       # Type stubs for the Rust module
        └── py.typed        # Tells type checkers: "this package has types"
```

The Rust code becomes a private module, `my_extension._core`. The leading underscore is the usual
Python hint: users import from `my_extension`, not from `_core`.

The template may pin an older PyO3 with extra features. Change that line in `Cargo.toml`:

```toml
# Cargo.toml
[package]
name = "my_extension"
version = "0.1.0"
edition = "2024"

[lib]
name = "_core"             # Must match the #[pymodule] name in lib.rs
crate-type = ["cdylib"]    # A shared library that Python can load

[dependencies]
pyo3 = "0.30"
```

### Your First Function

This is the function we want to speed up, and its Rust version:

```python
# Python — find all prime numbers up to n (Sieve of Eratosthenes)
def primes_up_to(n: int) -> list[int]:
    is_prime = [True] * (n + 1)
    for i in range(2, int(n**0.5) + 1):
        if is_prime[i]:
            for j in range(i * i, n + 1, i):
                is_prime[j] = False
    return [i for i in range(2, n + 1) if is_prime[i]]
```

```rust,ignore
// Rust — src/lib.rs
# extern crate pyo3;
use pyo3::prelude::*;

/// Return all prime numbers up to n.
#[pyfunction]                                   // Callable from Python
fn primes_up_to(n: usize) -> Vec<usize> {       // int in, list[int] out
    let mut is_prime = vec![true; n + 1];
    let mut i = 2;
    while i * i <= n {
        if is_prime[i] {
            for j in (i * i..=n).step_by(i) {
                is_prime[j] = false;
            }
        }
        i += 1;
    }
    (2..=n).filter(|&i| is_prime[i]).collect()
}

/// The Python module. Its name matches `[lib] name` in Cargo.toml.
#[pymodule]
mod _core {
    #[pymodule_export]
    use super::primes_up_to;                    // Like adding it to __all__
}
# fn main() {}
```

Apart from the `#[...]` lines, this is plain Rust. PyO3 writes the conversion code: a Python
`int` becomes a `usize`, and the `Vec<usize>` becomes a `list[int]`. The `///` comment
becomes the docstring.

Now pass the function on in `__init__.py`:

```python
# src/my_extension/__init__.py
from my_extension._core import primes_up_to

__all__ = ["primes_up_to"]
```

```bash
uv run python -c "import my_extension; print(my_extension.primes_up_to(20))"
# [2, 3, 5, 7, 11, 13, 17, 19]
```

`uv run` notices when `lib.rs` changed and rebuilds the package first. You don't need a separate build step.

### Is It Faster?

Measure it, with the Python version from above saved as `py_primes.py`:

```python
# bench.py — run with: uv run python bench.py
import time
from collections.abc import Callable

import my_extension
import py_primes


def measure(label: str, find_primes: Callable[[int], list[int]]) -> list[int]:
    start = time.perf_counter()
    primes = find_primes(10_000_000)
    print(f"{label}: {time.perf_counter() - start:.2f}s")
    return primes


slow = measure("Python", py_primes.primes_up_to)      # about 1s
fast = measure("Rust", my_extension.primes_up_to)     # about 0.05s
print(f"Same results: {slow == fast}")                # True
```

On the Apple Silicon laptop used here, Rust was more than 10 times faster. Your machine will differ.

> **Key insight**: Every call crosses a bridge, and arguments are converted (copied) on the way. One call that does a lot of work wins. A million tiny calls may not: move the *loop* to Rust, not just its body.

***

## Errors Become Exceptions

Return a `PyResult<T>`, and an `Err` arrives in Python as an ordinary exception. `PyResult<T>` is
short for `Result<T, PyErr>`, so everything from [Ch. 10](ch10-error-handling.md) still works.

```python
# Python — raise
def fibonacci(n: int) -> int:
    if n < 0:
        raise OverflowError("n must not be negative")
    previous, current = 1, 0
    for _ in range(n):
        previous, current = current, previous + current   # Python ints never overflow
    return current
```

```rust,ignore
// Rust — return Err(...)
# extern crate pyo3;
use pyo3::exceptions::PyOverflowError;
use pyo3::prelude::*;

/// Return the n-th Fibonacci number.
#[pyfunction]
fn fibonacci(n: u32) -> PyResult<u64> {         // u32: PyO3 rejects negative numbers for you
    let (mut previous, mut current) = (1u64, 0u64);
    for _ in 0..n {
        let next = previous
            .checked_add(current)               // None if it does not fit in a u64
            .ok_or_else(|| PyOverflowError::new_err(format!("fibonacci({n}) is too big")))?;
        previous = current;
        current = next;
    }
    Ok(current)
}
# fn main() {}
```

There is a `Py...` type for each built-in exception: `PyValueError`, `PyKeyError`, and so on.

### `?` Works Too

PyO3 already knows how to convert the common errors of the standard library, so `?` is often enough:

```rust,ignore
// Rust — ? turns a Rust error into a Python exception
# extern crate pyo3;
use pyo3::prelude::*;

/// Add up a file with one number per line.
#[pyfunction]
fn sum_file(path: &str) -> PyResult<i64> {
    let text = std::fs::read_to_string(path)?;  // io::Error → FileNotFoundError, ...
    let mut total = 0;
    for line in text.lines() {
        let number: i64 = line.trim().parse()?; // ParseIntError → ValueError
        total += number;
    }
    Ok(total)
}
# fn main() {}
```

In `_core`, change the export line to `use super::{fibonacci, primes_up_to, sum_file};`, and add both names to `__init__.py`. Then:

```python
# Python — nothing shows that this is Rust
from my_extension import fibonacci, sum_file

print(fibonacci(50))  # 12586269025

try:
    fibonacci(94)
except OverflowError as e:
    print(e)  # fibonacci(94) is too big

try:
    sum_file("missing.txt")
except FileNotFoundError as e:
    print(e)  # No such file or directory (os error 2)
```

For your own error enum, implement `From<AppError> for PyErr`, and `?` will use it
(see [Ch. 13](ch13-from-and-into-traits.md)).

### What About Panics?

A panic in a `#[pyfunction]` does not crash the interpreter. PyO3 catches it and raises a
`PanicException`. That class inherits from `BaseException`, so `except Exception:` does **not** catch it.
This is on purpose: a panic is a bug in the Rust code. For anything a caller might expect, return an `Err`.

***

## Sharing a Class

`#[pyclass]` turns a struct into a Python class. `#[pymethods]` marks the `impl` block that Python can see.

```python
# Python — the class we want
class Counter:
    def __init__(self, start: int = 0) -> None:
        if start < 0:
            raise ValueError("start must not be negative")
        self._value = start

    @property
    def value(self) -> int:
        return self._value

    def increment(self) -> None:
        self._value += 1

    def __repr__(self) -> str:
        return f"Counter(value={self._value})"
```

```rust,ignore
// Rust — the same class for Python
# extern crate pyo3;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

#[pyclass]
struct Counter {
    #[pyo3(get)]                                // Read-only property for Python
    value: i64,
}

#[pymethods]
impl Counter {
    #[new]                                      // Called by Counter(...)
    #[pyo3(signature = (start = 0))]            // Default arguments go here
    fn new(start: i64) -> PyResult<Self> {
        if start < 0 {
            return Err(PyValueError::new_err("start must not be negative"));
        }
        Ok(Counter { value: start })
    }

    fn increment(&mut self) {
        self.value += 1;
    }

    fn __repr__(&self) -> String {              // Dunder methods keep their names
        format!("Counter(value={})", self.value)
    }
}
# fn main() {}
```

```python
# Python — use it like any class (after you export Counter from _core and __init__.py)
from my_extension import Counter

counter = Counter(5)
counter.increment()
print(counter)        # Counter(value=6)
print(counter.value)  # 6
```

### PyO3 Quick Reference

| Python Concept | PyO3 | Notes |
|---------------|------|-------|
| Function | `#[pyfunction]` | Exposed to Python |
| Class | `#[pyclass]` | On the struct |
| Methods | `#[pymethods]` | On the `impl` block |
| Constructor | `#[new]` | Python's `__new__` |
| `__repr__`, `__len__`, `__getitem__`, ... | `fn __repr__(&self)`, ... | Same names, inside `#[pymethods]` |
| Default argument | `#[pyo3(signature = (start = 0))]` | On the function |
| Property | `#[pyo3(get, set)]`, or `#[getter]` / `#[setter]` | On a field, or on a method |
| `@staticmethod` / `@classmethod` | `#[staticmethod]` / `#[classmethod]` | Inside `#[pymethods]` |
| `raise ValueError("...")` | `Err(PyValueError::new_err("..."))` | Return `PyResult<T>` |

***

## Releasing the GIL

Rust code called from Python holds the GIL, like any Python function. While it runs, no other Python thread
can. If your function works for a long time without touching Python objects, let go of the GIL with `py.detach`:

```rust,ignore
// Rust — let other Python threads run in the meantime
# extern crate pyo3;
use pyo3::prelude::*;

# fn primes_up_to(n: usize) -> Vec<usize> { (2..=n).filter(|i| (2..*i).all(|d| i % d != 0)).collect() }
#
/// Count the primes up to n.
#[pyfunction]
fn count_primes(py: Python<'_>, n: usize) -> usize {    // PyO3 fills in py; callers pass only n
    py.detach(|| primes_up_to(n).len())                 // No GIL inside this closure
}
# fn main() {}
```

Export it as before. Now ordinary Python threads run your Rust code in parallel:

```python
# Python — threads that really help
from concurrent.futures import ThreadPoolExecutor

from my_extension import count_primes

limits: list[int] = [50_000_000] * 4
with ThreadPoolExecutor(max_workers=4) as pool:
    print(list(pool.map(count_primes, limits)))
```

Time it with and without the `detach` line, and you see the difference.

The compiler keeps you honest here. A Python object cannot be used inside the closure,
because touching one without the GIL is not safe. Convert to Rust types first, then detach.

> Older tutorials call this method `allow_threads`. It is the same idea under its former name.
>
> 📌 **See also**: [Ch. 17 — Threads](ch17-concurrency.md) for threads and Rayon on the Rust side.

***

## Type Stubs: Help `ty` See Your Module

A type checker cannot look inside a compiled module. It reads a **stub file** instead: only signatures,
with `...` as the body. The template made one for you, so replace its contents:

```python
# src/my_extension/_core.pyi
from typing import Self

class Counter:
    def __new__(cls, start: int = 0) -> Self: ...
    @property
    def value(self) -> int: ...
    def increment(self) -> None: ...

def count_primes(n: int) -> int: ...
def fibonacci(n: int) -> int: ...
def primes_up_to(n: int) -> list[int]: ...
def sum_file(path: str) -> int: ...
```

Now `ty check` and your editor understand the module, and `fibonacci("ten")` is flagged before you run it.

Nobody checks the stub against the Rust code: when you change a Rust signature, change the
stub too. To catch mistakes, test the module from Python with pytest (see [Ch. 16](ch16-testing.md)).

***

## When and Why to Use Unsafe

You have now called Rust from Python without writing `unsafe` once. PyO3 uses it for you, underneath.
`unsafe` is an escape hatch. It tells the compiler: "I'm doing something you can't verify,
but I promise it's correct." Ordinary Python has no equivalent. `ctypes` comes close, but nothing in the code marks the danger.

### What unsafe Allows

The `unsafe` keyword lets you do five things that safe Rust forbids:

1. Dereference raw pointers
2. Call `unsafe` functions, including C functions
3. Access mutable static variables
4. Implement `unsafe` traits
5. Read the fields of a union

Everything else stays on: the borrow checker and the type checker still work inside the block.

### Calling a C Function

FFI (foreign function interface) means calling code written in another language. Here is C's `abs`:

```python
# Python — ctypes trusts you completely
import ctypes

libc = ctypes.CDLL(None)  # The C library (macOS and Linux)


def c_abs(x: int) -> int:
    return libc.abs(x)


print(c_abs(-42))  # 42
```

```rust
// Rust — a small unsafe block inside a safe function
unsafe extern "C" {                     // "I promise these signatures are right"
    fn abs(input: i32) -> i32;
}

fn c_abs(x: i32) -> Option<i32> {
    if x == i32::MIN {
        return None;                    // +2147483648 does not fit in an i32
    }
    // SAFETY: C's abs() is undefined only for i32::MIN, which we ruled out above.
    Some(unsafe { abs(x) })
}

fn main() {
    println!("{:?}", c_abs(-42));       // Some(42)
    println!("{:?}", c_abs(i32::MIN));  // None
}
```

> **The pattern**: a safe function checks the conditions, then a small `unsafe` block relies on them. A `// SAFETY:` comment says why it is correct. Callers never see `unsafe`.

### Letting C Call Rust

The other direction needs a function with a C calling convention and an unchanged name:

```rust
// Rust — callable from C, or from Python's ctypes
#[unsafe(no_mangle)]                    // Keep the name "add_numbers" in the library
pub extern "C" fn add_numbers(a: i32, b: i32) -> i32 {
    a.wrapping_add(b)                   // Never panics
}
# fn main() { assert_eq!(add_numbers(2, 3), 5); }
```

Why is the attribute `unsafe`? Two functions with the same name in one program would clash, and the
compiler cannot check that. (Before edition 2024 you wrote `#[no_mangle]` and `extern "C" { }`. You will still see both online.)

Two rules for raw FFI:

- **Don't let a panic reach the edge.** A panic that leaves an `extern "C"` function aborts the whole process: no traceback, no `except`. Return an error code instead.
- **Put `#[repr(C)]` on structs that C reads.** Otherwise Rust may reorder the fields.

### When to Use unsafe

| Situation | Do you need `unsafe`? |
|-----------|-----------------------|
| Application code | Almost never. Look for a safe crate first |
| Python extension | No, PyO3 does it for you |
| Using a C library | Yes, unless a crate already wraps it |
| "The borrow checker is annoying" | No. That is a design question, see [Ch. 6](ch06-ownership-and-borrowing.md) |

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Moving Average</strong> (click to expand)</summary>

**Challenge**: Write a `#[pyfunction]` that Python sees as `moving_average(values: list[float], window: int) -> list[float]`:
1. Each result is the mean of `window` neighbouring values: `moving_average([1.0, 2.0, 3.0, 4.0], 2)` gives `[1.5, 2.5, 3.5]`
2. A window of 0, or one longer than the list, raises a `ValueError` with a helpful message
3. The calculation runs without the GIL

Add the line for the stub file too. *Hint*: slices have a method `.windows(n)`.

<details>
<summary>🔑 Solution</summary>

```rust,ignore
# extern crate pyo3;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// Return the mean of each group of `window` neighbouring values.
#[pyfunction]
fn moving_average(py: Python<'_>, values: Vec<f64>, window: usize) -> PyResult<Vec<f64>> {
    if window == 0 || window > values.len() {
        return Err(PyValueError::new_err(format!(
            "window must be at least 1 and at most the number of values ({}), got {window}",
            values.len()
        )));
    }
    Ok(py.detach(|| {
        values
            .windows(window)
            .map(|group| group.iter().sum::<f64>() / window as f64)
            .collect()
    }))
}
# fn main() {}
```

```python
# _core.pyi
def moving_average(values: list[float], window: int) -> list[float]: ...
```

Export it from `_core` and `__init__.py` as before.

**Key takeaway**: `.windows(0)` panics, and Python would see a `PanicException` that `except Exception:` misses. Checking first gives the caller a normal `ValueError`. `values` is already a Rust `Vec`, so the work can run without the GIL.

</details>
</details>

***

## Practice

Do these now, while the chapter is fresh. Click one if you opened the book with `tools/play.py`, or check yourself with `./ex ch19` in the `exercises` folder ([how it works](ch00-introduction.md#how-to-use-this-book)).

| Exercise | What you practise | Level |
|----------|-------------------|-------|
| `unsafe-and-testing 5` | A safe wrapper around `unsafe` | medium |
