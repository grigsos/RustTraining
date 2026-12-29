## Exceptions vs Result

> **What you'll learn:** `Result<T, E>` vs `try`/`except`, the `?` operator for concise error propagation, when to panic instead,
> custom error types with `thiserror`, `anyhow` for applications, and why explicit errors prevent hidden bugs.
>
> **Difficulty:** 🟡 Intermediate

This is one of the biggest mindset changes for Python developers. Python uses exceptions
for error handling — errors can be thrown from anywhere and caught anywhere (or not at all).
Rust uses `Result<T, E>` — errors are ordinary values that a function returns.

### The Two Result Variants

You know `Option` from Ch. 8: a value or nothing. `Result` is its sibling: a value or *a reason why not*.

```python
# Python — failure is raised
def divide(a: float, b: float) -> float:
    if b == 0:
        raise ValueError("division by zero")
    return a / b

try:
    print(f"Result: {divide(10.0, 0.0)}")
except ValueError as e:
    print(f"Error: {e}")
```

```rust
// Rust — failure is returned
// Result is already in the standard library, so don't define it yourself:
//     enum Result<T, E> {
//         Ok(T),    // Success — contains the value
//         Err(E),   // Failure — contains the error
//     }

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("division by zero".to_string())  // Like: raise ValueError("...")
    } else {
        Ok(a / b)                            // Like: return a / b
    }
}

// Handling a Result — like try/except but explicit
match divide(10.0, 0.0) {
    Ok(result) => println!("Result: {result}"),
    Err(msg) => println!("Error: {msg}"),
}
```

### A Real Example: load_users

The rest of this chapter improves one small function. It reads a JSON file of users and
checks that everyone has a name. Three things can go wrong: the file, the JSON, and the data.

```python
# Python — exceptions can be thrown from anywhere
import json


def load_users(path: str) -> list[dict]:
    with open(path) as f:
        users = json.load(f)
    for user in users:
        if not user["name"]:
            raise ValueError(f"user {user['id']} has no name")
    return users
    # What can this throw?
    # FileNotFoundError? PermissionError? JSONDecodeError? KeyError?
    # You can't tell from the function signature!

try:
    print(load_users("missing.json"))
except (OSError, ValueError) as e:   # JSONDecodeError is a ValueError
    print(f"Error: {e}")
```

```rust
// Rust, step 1 — everything by hand
// Cargo.toml: serde = { version = "1", features = ["derive"] }, serde_json = "1"
# extern crate serde;
# extern crate serde_json;
use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]   // Deserialize = serde can build a User from JSON
struct User {
    id: u32,
    name: String,
}

fn load_users(path: &str) -> Result<Vec<User>, String> {
    let text = match fs::read_to_string(path) {            // returns a Result
        Ok(text) => text,
        Err(e) => return Err(format!("cannot read file: {e}")),
    };
    let users: Vec<User> = match serde_json::from_str(&text) {   // returns a Result
        Ok(users) => users,
        Err(e) => return Err(format!("bad JSON: {e}")),
    };
    for user in &users {
        if user.name.is_empty() {
            return Err(format!("user {} has no name", user.id));
        }
    }
    Ok(users)
}

match load_users("missing.json") {
    Ok(users) => println!("{users:?}"),
    Err(e) => println!("Error: {e}"),
}
```

The signature now says that this can fail. But it is long, and the error is only a `String`:
the message is kept, the original error object is not. We will fix both.

### Key Differences

```text
Python:                                 Rust:
─────────                               ─────
- Errors are exceptions (thrown)        - Errors are values (returned)
- Hidden control flow (stack unwinding) - Explicit control flow (? operator)
- Can't tell errors from the signature  - Expected errors are in the return type
- Uncaught exceptions crash at runtime  - Ignoring a Result is a compiler warning
- You may forget the try/except         - To get the value out, you must deal with Err
- Broad except catches everything       - match arms are exhaustive
```

***

## The ? Operator

The `?` operator is Rust's equivalent of letting exceptions propagate up the call stack,
but it's visible and explicit.

```python
# Python — exceptions propagate silently up the call stack
def read_username() -> str:
    with open("config.txt") as f:      # FileNotFoundError propagates
        return f.readline().strip()    # OSError propagates

def greet() -> None:
    name = read_username()             # If this throws, greet() also throws
    print(f"Hello, {name}!")           # This is skipped on error

# The error propagation is INVISIBLE — you have to read the implementation
# to know what exceptions might escape.
```

```rust
// Rust — ? propagates errors, but it's visible in the code AND the signature
use std::fs;
use std::io;

fn read_username() -> Result<String, io::Error> {
    let contents = fs::read_to_string("config.txt")?;  // ? = propagate on Err
    Ok(contents.lines().next().unwrap_or("").to_string())
}

fn greet() -> Result<(), io::Error> {
    let name = read_username()?;       // ? = if Err, return Err immediately
    println!("Hello, {name}!");        // Only reached on Ok
    Ok(())                             // Success, with nothing to return
}
# let _ = greet();

// The ? says: "if this is Err, return it from THIS function immediately."
// It's like Python's exception propagation, but:
// 1. It's visible (you see the ?)
// 2. It's in the return type (Result<..., io::Error>)
```

Because `?` returns from the function, it only works in a function that itself returns a
`Result` (or an `Option`, as in Ch. 8). Forgetting that is a classic first error:

```rust,compile_fail,E0277
fn main() {
    let text = std::fs::read_to_string("config.txt")?;  // ❌ main() returns nothing,
    println!("{text}");                                 //    so ? has nowhere to put the error
}
```

### Chaining with ?

Back to `load_users`. Its steps fail with *different* error types, but a function has only one
return type. So we make an enum with one variant per kind of failure:

```rust
// Rust, step 2 — `?` replaces the match blocks
# extern crate serde;
# extern crate serde_json;
use serde::Deserialize;
use std::{fs, io};

# #[derive(Debug, Deserialize)]
# struct User { id: u32, name: String }
#
#[derive(Debug)]
enum AppError {                 // Not a full error type yet; thiserror does that below
    Io(io::Error),              // The original error is kept inside
    Json(serde_json::Error),
    Validation { field: String, message: String },
}

fn check_names(users: &[User]) -> Result<(), AppError> {
    for user in users {
        if user.name.is_empty() {
            return Err(AppError::Validation {
                field: "name".to_string(),
                message: format!("user {} has no name", user.id),
            });
        }
    }
    Ok(())
}

fn load_users(path: &str) -> Result<Vec<User>, AppError> {
    let text = fs::read_to_string(path).map_err(AppError::Io)?;  // map_err wraps the error
    let users: Vec<User> = serde_json::from_str(&text).map_err(AppError::Json)?;
    check_names(&users)?;       // Already an AppError, nothing to wrap
    Ok(users)
}
// Every ? is a potential early return — and they're all visible!

match load_users("missing.json") {
    Ok(users) => println!("{users:?}"),
    Err(AppError::Io(e)) => println!("File problem: {e}"),        // like except OSError
    Err(AppError::Json(e)) => println!("JSON problem: {e}"),      // like except JSONDecodeError
    Err(AppError::Validation { field, message }) => println!("Bad {field}: {message}"),
}
```

```mermaid
flowchart TD
    A["read_to_string(path)?"] -->|Ok| B["serde_json::from_str(&text)?"]
    A -->|Err| X["Return Err(AppError::Io)"]
    B -->|Ok| C["check_names(&users)?"]
    B -->|Err| Y["Return Err(AppError::Json)"]
    C -->|Ok| E["Ok(users) ✅"]
    C -->|Err| Z["Return Err(AppError::Validation)"]
    style E fill:#d4edda,stroke:#28a745
    style X fill:#f8d7da,stroke:#dc3545
    style Y fill:#f8d7da,stroke:#dc3545
    style Z fill:#f8d7da,stroke:#dc3545
```

> **Key insight**: Each `?` is an exit point you can see. In Python, any line might throw, and you can't tell which without reading the docs.

***

## When to Panic

Rust does have something that looks like an uncaught exception: a **panic**. It prints a
message and stops the current thread; in the main thread, that ends your program. You have
already met `unwrap()`, which panics on `None` and on `Err`.

```python
# Python — a bug in your code raises too
scores: list[int] = []

first = scores[0]  # 💥 IndexError: list index out of range
```

```rust,should_panic
// Rust — a bug in your code panics
let scores: Vec<i32> = Vec::new();

let first = scores[0];  // 💥 index out of bounds: the len is 0 but the index is 0
# println!("{first}");
```

A panic does not appear in any function signature. So the question is always: is this
failure *expected*, or is it a *bug*?

| Situation | Use | Python habit |
|-----------|-----|--------------|
| File missing, bad user input, network down | `Err(...)` | `raise` something the caller catches |
| "This can never happen" (a bug if it does) | `panic!("...")`, `assert!(...)` | `assert` |
| You know it is `Ok`, the compiler doesn't | `.expect("why it cannot fail")` | A comment and some hope |
| Tests, quick experiments | `.unwrap()` | Let it crash |

```rust
// expect() is unwrap() with a reason — the message is shown if you were wrong
let port: u16 = "8080".parse().expect("hard-coded port is a valid number");

// Not sure the item is there? Ask, don't index:
let scores: Vec<i32> = Vec::new();
match scores.first() {                  // Option, like scores.get(0)
    Some(score) => println!("{score}"),
    None => println!("no scores yet, port {port}"),
}
```

> **Key insight**: `Err` is for the caller to handle, a panic is for the programmer to fix. Don't use panics as `try`/`except`.

***

## Custom Error Types with thiserror

Our `AppError` still has two problems: every `?` needs a `map_err`, and the enum has no
human-readable messages. The `thiserror` crate writes both for you.

```python
# Python — custom exception classes
class AppError(Exception):
    pass

class NotFoundError(AppError):
    def __init__(self, entity: str, id: int):
        self.entity = entity
        self.id = id
        super().__init__(f"{entity} with id {id} not found")

class ValidationError(AppError):
    def __init__(self, field: str, message: str):
        self.field = field
        super().__init__(f"validation error on {field}: {message}")

# Usage:
def find_user(users: list[dict], user_id: int) -> dict:
    for user in users:
        if user["id"] == user_id:
            return user
    raise NotFoundError("User", user_id)
```

```rust
// Rust, step 3 — error enums with thiserror
// Cargo.toml: also add thiserror = "2"
# extern crate serde;
# extern crate serde_json;
# extern crate thiserror;
use serde::Deserialize;
use std::fs;
use thiserror::Error;

# #[derive(Debug, Deserialize)]
# struct User { id: u32, name: String }
#
#[derive(Debug, Error)]
enum AppError {
    #[error("{entity} with id {id} not found")]        // The message, like super().__init__(...)
    NotFound { entity: String, id: u32 },

    #[error("validation error on {field}: {message}")]
    Validation { field: String, message: String },

    #[error("could not read the file")]
    Io(#[from] std::io::Error),        // ? converts io::Error → AppError::Io

    #[error("could not parse the JSON")]
    Json(#[from] serde_json::Error),   // ? converts serde_json::Error → AppError::Json
}

# fn check_names(users: &[User]) -> Result<(), AppError> {
#     for user in users {
#         if user.name.is_empty() {
#             return Err(AppError::Validation {
#                 field: "name".to_string(),
#                 message: format!("user {} has no name", user.id),
#             });
#         }
#     }
#     Ok(())
# }
#
fn load_users(path: &str) -> Result<Vec<User>, AppError> {
    let text = fs::read_to_string(path)?;       // No map_err!
    let users: Vec<User> = serde_json::from_str(&text)?;
    check_names(&users)?;                       // Same as in step 2
    Ok(users)
}

fn find_user(users: &[User], id: u32) -> Result<&User, AppError> {
    users
        .iter()
        .find(|user| user.id == id)             // Option<&User>
        .ok_or_else(|| AppError::NotFound {     // None → Err; only built on failure
            entity: "User".to_string(),
            id,
        })
}

if let Err(e) = load_users("missing.json") {
    println!("{e}");                            // could not read the file
}
if let Err(e) = find_user(&[], 42) {
    println!("{e}");                            // User with id 42 not found
}
```

> **What `#[from]` does**: it writes the conversion from the library's error to your variant, and `?` calls that conversion whenever the two error types differ.

```mermaid
graph TD
    AE["AppError (enum)"] --> NF["NotFound<br/>{ entity, id }"]
    AE --> VE["Validation<br/>{ field, message }"]
    AE --> IO["Io(std::io::Error)<br/>#[from]"]
    AE --> JSON["Json(serde_json::Error)<br/>#[from]"]
    IO2["std::io::Error"] -->|"auto-convert via From"| IO
    JSON2["serde_json::Error"] -->|"auto-convert via From"| JSON
    style AE fill:#d4edda,stroke:#28a745
    style NF fill:#fff3cd
    style VE fill:#fff3cd
    style IO fill:#fff3cd
    style JSON fill:#fff3cd
    style IO2 fill:#f8d7da
    style JSON2 fill:#f8d7da
```

> 📌 **See also**: [Ch. 13 — From and Into Traits](ch13-from-and-into-traits.md) shows how to write such a conversion yourself.

***

## anyhow for Applications

An error enum is worth it when callers react differently to each failure. Often they don't:
a script just wants to stop with a helpful message. That is what `anyhow` is for. One error
type holds any error, and `.context()` adds what you were doing at the time.

```python
# Python — `raise ... from e` adds context and keeps the cause
import json


def load_users(path: str) -> list[dict]:
    try:
        with open(path) as f:
            users = json.load(f)
    except OSError as e:
        raise RuntimeError(f"could not read {path}") from e
    except json.JSONDecodeError as e:
        raise RuntimeError(f"{path} is not valid JSON") from e
    for user in users:
        if not user["name"]:
            raise RuntimeError(f"user {user['id']} has no name")
    return users

users = load_users("missing.json")
print(f"{len(users)} users")
```

```rust,no_run
// Rust, step 4 — no error enum at all
// Cargo.toml: add anyhow = "1" (thiserror is not needed here)
# extern crate anyhow;
# extern crate serde;
# extern crate serde_json;
use anyhow::{Context, bail};
use serde::Deserialize;
use std::fs;

# #[derive(Debug, Deserialize)]
# struct User { id: u32, name: String }
#
fn load_users(path: &str) -> anyhow::Result<Vec<User>> {   // the error type is filled in
    let text = fs::read_to_string(path)
        .with_context(|| format!("could not read {path}"))?;    // text built only on failure
    let users: Vec<User> = serde_json::from_str(&text)
        .context("the users file is not valid JSON")?;          // fixed text: plain context()
    for user in &users {
        if user.name.is_empty() {
            bail!("user {} has no name", user.id);              // short for return Err(...)
        }
    }
    Ok(users)
}

fn main() -> anyhow::Result<()> {    // main may return a Result, so ? works here
    let users = load_users("missing.json")?;
    println!("{} users", users.len());
    Ok(())
}
```

When `main` returns an `Err`, Rust prints it and exits with code 1. You get the whole story,
like Python's "direct cause of the following exception", without the traceback:

```text
Error: could not read missing.json

Caused by:
    No such file or directory (os error 2)
```

### Which One Do I Use?

| | `thiserror` | `anyhow` |
|---|---|---|
| You write | An enum with your own variants | Nothing, just `anyhow::Result<T>` |
| Callers can | `match` on each kind of failure | Mostly just report it |
| Typical home | Libraries, core logic | Applications, scripts, `main` |
| Python cousin | Your own exception classes | `except Exception as e:` and log it |

They work well together: `?` turns an `AppError` from step 3 into an `anyhow::Error` for you.

> You will also see `Result<T, Box<dyn std::error::Error>>`. `Box<dyn Error>` is the standard library's catch-all, meaning "some error, whatever its type": like `anyhow`, but without `.context()`.

***

## Error Handling Quick Reference

| Python | Rust | Notes |
|--------|------|-------|
| `raise ValueError("msg")` | `return Err(AppError::Validation {...})` | Explicit return |
| `try: ... except:` | `match result { Ok(v) => ..., Err(e) => ... }` | Exhaustive |
| `except ValueError as e:` | `Err(AppError::Validation { .. }) =>` | Pattern match |
| `except Exception as e:` | `anyhow::Error` or `Box<dyn Error>` | Any error |
| `raise ... from e` | `#[from]`, or `.context()` with anyhow | Keeps the cause |
| `except A: raise B` | `.map_err(...)` | Translates the error |
| `assert`, "can't happen" | `assert!`, `panic!`, `.expect("why")` | Bugs only |
| `finally:` | `Drop` trait (automatic) | Deterministic cleanup |
| `with open(...):` | Scope-based drop (automatic) | RAII pattern |
| Exception propagates silently | `?` propagates visibly | Always in return type |
| `isinstance(e, ValidationError)` | `matches!(e, AppError::Validation { .. })` | Type checking |

> 📌 **See also**: Ch. 21 covers translating `try`/`except` patterns to Rust in a real codebase.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Parse Config Value</strong> (click to expand)</summary>

**Challenge**: Write a function `parse_port(s: &str) -> Result<u16, String>` that:
1. Rejects empty strings with error `"empty input"`
2. Parses the string to `u16`, mapping the parse error to `"invalid number: {original_error}"`
3. Rejects ports below 1024 with `"port {n} is privileged"`

Call it with `""`, `"hello"`, `"80"`, and `"8080"` and print the results.

<details>
<summary>🔑 Solution</summary>

```rust
fn parse_port(s: &str) -> Result<u16, String> {
    if s.is_empty() {
        return Err("empty input".to_string());
    }
    let port: u16 = s.parse().map_err(|e| format!("invalid number: {e}"))?;
    if port < 1024 {
        return Err(format!("port {port} is privileged"));
    }
    Ok(port)
}

fn main() {
    for input in ["", "hello", "80", "8080"] {
        match parse_port(input) {
            Ok(port) => println!("✅ {input} → {port}"),
            Err(e) => println!("❌ {input:?} → {e}"),
        }
    }
}
```

**Key takeaway**: `?` with `.map_err()` replaces `try`/`except ValueError as e: raise ConfigError(f"...{e}")`: the message is kept, the original error object is not. Here a `String` is enough; when callers need to tell errors apart, use an enum. Every error path is visible in the return type.

</details>
</details>

***


