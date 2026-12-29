## Rust Modules vs Python Packages

> **What you'll learn:** `mod` and `use` vs `import`, visibility (`pub`) vs Python's convention-based privacy,
> Cargo.toml vs pyproject.toml, crates.io vs PyPI, and workspaces vs monorepos.
>
> **Difficulty:** 🟢 Beginner

In Python a module is a file. In Rust a module is a named box of code, and you can write one
anywhere, even in the middle of a file: `mod name { ... }`. So let's learn the privacy rules
in one file first, and spread the code over several files after that.

### Visibility — Private by Default
```python
# Python — "we're all adults here"
class User:
    def __init__(self) -> None:
        self.name = "Alice"       # Public (by convention)
        self._age = 30            # "Private" (convention: single underscore)
        self.__secret = "shhh"    # Name-mangled (not truly private)


# Nothing stops you from accessing _age or even __secret
user = User()
print(user._age)                  # 30 — works fine
print(user._User__secret)         # shhh — works too (name mangling)
```

```rust
// Rust — private is enforced by the compiler
mod user {                       // A module, written inline
    pub struct User {
        pub name: String,        // Public — anyone can access
        age: i32,                // Private — only code inside `mod user` can access
    }

    impl User {
        pub fn new(name: &str, age: i32) -> Self {
            let user = User { name: name.to_string(), age };
            assert!(user.is_valid());    // Private method: fine, we are inside the module
            user
        }

        pub fn age(&self) -> i32 {       // Public getter
            self.age
        }

        fn is_valid(&self) -> bool {     // Private method
            self.age > 0
        }
    }
}

use user::User;                  // Like `from user import User`

fn main() {
    let user = User::new("Alice", 30);
    println!("{}", user.name);       // ✅ Public
    println!("{}", user.age());      // ✅ Public method (getter)
    // println!("{}", user.age);     // ❌ Error: field `age` of struct `User` is private
    // user.is_valid();              // ❌ Error: method `is_valid` is private
}
```

There are three rules:

1. Functions, structs, enums, modules and struct fields are private until you write `pub`, each field separately.
   The variants of a `pub enum` are public automatically.
2. "Private" means private to the **module**, not to the struct. All code in the same module can see it.
3. Modules nested inside can see it too. A child sees its parent's private items, but not the other way round.

> **⚠️ Watch out**: Because of rule 2, `user.age` *does* compile if you put `User` and `main`
> together without the `mod user { }` around it. The wall is the module.

A struct with a private field also cannot be built from outside with `User { ... }`.
That is why it needs a `new()`, and why nobody can skip the check inside it.

***

## Splitting Modules into Files

### Python Module System
```python
# Python — files are modules, directories with __init__.py are packages

# myproject/
# ├── __init__.py          # Makes it a package
# ├── main.py
# ├── utils/
# │   ├── __init__.py      # Makes utils a sub-package
# │   ├── helpers.py
# │   └── validators.py
# └── models/
#     ├── __init__.py
#     ├── user.py
#     └── product.py

# In main.py:
from myproject.models.user import User

# In models/user.py:
from myproject.utils import format_name

# In utils/__init__.py:
from .helpers import format_name  # Re-export: a shorter path for users
```

### Rust Module System
```rust,ignore
// Rust — mod declarations create the module tree, files provide content

// src/
// ├── main.rs              # Crate root — declares modules
// ├── utils.rs             # The utils module (like utils/__init__.py)
// ├── utils/
// │   ├── helpers.rs
// │   └── validators.rs
// ├── models.rs            # The models module
// └── models/
//     ├── user.rs
//     └── product.rs

// In src/main.rs:
mod models;                     // Look for src/models.rs
mod utils;                      // Look for src/utils.rs

use crate::models::user::User;  // crate = this program; the path starts at main.rs

// In src/models.rs:
pub mod product;                // Look for src/models/product.rs
pub mod user;                   // Look for src/models/user.rs

// In src/models/user.rs:
use crate::utils::format_name;

// In src/utils.rs:
pub mod helpers;                // Declares utils/helpers.rs, visible from outside utils
pub mod validators;

pub use self::helpers::format_name;   // Re-export: a shorter path for users
```

`mod utils;` with a semicolon is the inline `mod utils { ... }` from before, with the braces' content moved to a file.

```mermaid
graph TD
    A["main.rs<br/>(crate root)"] -->|"mod utils;"| D["utils.rs"]
    A -->|"mod models;"| G["models.rs"]
    D -->|"pub mod helpers;"| E["utils/helpers.rs"]
    D -->|"pub mod validators;"| F["utils/validators.rs"]
    G -->|"pub mod user;"| H["models/user.rs"]
    G -->|"pub mod product;"| I["models/product.rs"]
    style A fill:#d4edda,stroke:#28a745
    style D fill:#fff3cd,stroke:#ffc107
    style G fill:#fff3cd,stroke:#ffc107
```

> **Python equivalent**: Think of `utils.rs` as `utils/__init__.py` — it declares what the module contains and exports. The crate root (`main.rs` / `lib.rs`) is like your top-level package `__init__.py`.

**`mod` is not `import`.** This is the classic trap. `mod` says "this file is part of my program",
and you write it once per file, in the parent. `use` says "let me call this by a shorter name",
and you write it wherever you like. Apart from the crate root, a file that no `mod` mentions is not compiled at all.

`use` also runs no code. In Python, the first `import` executes the module, so imports cost startup time
(3.15 added `lazy import` for that), and import order and circular imports can bite you. In Rust, two modules of the same crate can `use` each other freely.

> **Older layout**: In many projects you will see `utils/mod.rs` instead of `utils.rs`. Both work and mean
> the same thing. Pick one per module: with both files present, the compiler stops with an error.

### How a Name Is Found

The first word of a path says where to start looking:

| Path starts with | Looks in | Python |
|------------------|----------|--------|
| `crate::` | The root of your own crate | `from myproject.utils import ...` |
| `self::` | This module | `from .helpers import ...` in `__init__.py` |
| `super::` | The parent module | `from . import sibling` in a normal file |
| `std::`, `reqwest::`, ... | The standard library, or a crate from `Cargo.toml` | `import os`, `import requests` |
| anything else | This module: its own items and what it brought in with `use`. Then the names Rust always provides (`Vec`, `Some`, ...) | A name in the current file, then built-ins like `len` |

```rust
mod utils {
    pub fn shout(text: &str) -> String {
        text.to_uppercase()
    }

    pub mod greetings {
        use super::shout;                       // From the parent module

        pub fn hello(name: &str) -> String {
            shout(&format!("hello, {name}"))
        }
    }
}

mod app {
    use crate::utils::greetings;                // From the crate root: works in any file

    pub fn run() -> String {
        greetings::hello("ada")                 // Bring in the module, then call module::function
    }
}

fn main() {
    println!("{}", app::run());                 // HELLO, ADA
}
```

> **⚠️ Watch out**: `use utils::greetings;` works in `main.rs`, because `utils` is declared right there.
> The same line in another file fails. The rule that always works: **start with `crate::` for your own code**.

### Key Differences

| Concept | Python | Rust |
|---------|--------|------|
| Module = file | ✅ Automatic | Must declare with `mod` |
| Package = directory | `utils/__init__.py` | `utils.rs` beside `utils/` |
| Public by default | ✅ Everything | ❌ Private by default |
| Mark visibility | `_prefix` = private (convention) | `pub` = public (enforced) |
| Visible inside the project only | No equivalent | `pub(crate)` |
| Import syntax | `from x import y` | `use x::y;` |
| Import with another name | `import x as z` | `use x as z;` |
| Wildcard import | `from x import *` | `use x::*;` (discouraged) |
| Absolute imports | `from myproject.x import y` | `use crate::x::y;` |
| Relative imports | `from . import sibling` | `use super::sibling;` |
| Re-export | Import it in `__init__.py` | `pub use inner::Thing;` |

***

## Crates vs PyPI Packages

A **crate** is one compiled unit: a library or a program. A **package** is a `Cargo.toml` with its
crates. Most packages hold one crate, so people mix the two words, and you can too.

### Python Packages (PyPI)
```bash
# Python (with uv)
uv add requests                # Install from PyPI (adds to pyproject.toml)
uv add "requests>=2.28"        # Version constraint: 2.28 or anything newer
# uv.lock is updated automatically (older projects: pip freeze > requirements.txt)
uv sync                        # Reproduce the environment
```

### Rust Crates (crates.io)
```bash
# Rust
cargo add reqwest              # Install from crates.io (adds to Cargo.toml)
cargo add reqwest@0.13         # Version constraint: >=0.13.0, but <0.14.0
# Cargo.lock is updated automatically
cargo build                    # Downloads and compiles dependencies
```

> **Key insight**: A plain version in `Cargo.toml` already has an upper limit. `"0.13"` accepts
> `0.13.9` but not `0.14.0`, and `"1.2"` accepts `1.9` but not `2.0`: only updates that should not break your code.

### Cargo.toml vs pyproject.toml
```toml
# Python — pyproject.toml
[project]
name = "my-project"
version = "0.1.0"
requires-python = ">=3.15"
dependencies = [
    "pydantic>=2",
    "httpx[http2]>=0.28",      # With an extra
]

[dependency-groups]
dev = ["pytest>=8"]
```

```toml
# Rust — Cargo.toml
[package]
name = "my-project"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = { version = "1.0", features = ["derive"] }  # With feature flags (like extras)
reqwest = { version = "0.13", features = ["json"] }
tokio = { version = "1", features = ["full"] }
log = "0.4"

[dev-dependencies]
mockall = "0.15"
```

A crate from `Cargo.toml` needs no `mod`: just write `use reqwest::Client;`. If its name
has a dash, the code uses an underscore: `my-project` becomes `my_project`.

### Essential Crates for Python Developers

| Python Library | Rust Crate | Purpose |
|---------------|------------|---------|
| `requests` | `reqwest` | HTTP client |
| `json` (stdlib) | `serde_json` | JSON parsing |
| `pydantic` | `serde` (+ `garde` or `validator`) | Typed (de)serialization (+ range, length... checks) |
| `pathlib` | `std::path` (stdlib) | Path handling |
| `os` / `shutil` | `std::fs` (stdlib) | File operations |
| `re` | `regex` | Regular expressions |
| `logging` | `tracing` / `log` | Logging |
| `click` / `argparse` | `clap` | CLI argument parsing |
| `asyncio` | `tokio` | Async runtime |
| `datetime` | `chrono` | Date and time |
| `pytest` | Built-in + `rstest` | Testing |
| `dataclasses` | `#[derive(...)]` | Data structures |
| `typing.Protocol` | Traits (Ch. 12) | Shared behaviour (you must write the `impl`) |
| `subprocess` | `std::process` (stdlib) | Run external commands |
| `sqlite3` | `rusqlite` | SQLite |
| `sqlalchemy` | `diesel` / `sqlx` | ORM / SQL toolkit |
| `fastapi` | `axum` / `actix-web` | Web framework |

***

## Workspaces vs Monorepos

A workspace is several packages in one repository that are developed together. If you know uv
workspaces, you already know the idea.

### The Directory Trees
```text
# Python — uv workspace
myproject/
├── pyproject.toml           # Workspace root
├── uv.lock                  # Single lock file for all packages
└── packages/
    ├── shared/
    │   ├── pyproject.toml   # Each package has its own config
    │   └── src/shared/...
    ├── api/
    │   ├── pyproject.toml
    │   └── src/api/...
    └── cli/
        ├── pyproject.toml
        └── src/cli/...
```

```text
# Rust — Cargo workspace
myproject/
├── Cargo.toml               # Workspace root
├── Cargo.lock               # Single lock file for all crates
├── shared/
│   ├── Cargo.toml           # Each crate has its own config
│   └── src/lib.rs
├── api/
│   ├── Cargo.toml
│   └── src/lib.rs
└── cli/
    ├── Cargo.toml
    └── src/main.rs
```

### The Config Files
```toml
# Python — pyproject.toml at the root
[tool.uv.workspace]
members = ["packages/*"]

# Python — packages/api/pyproject.toml (`uv add --package api shared` writes this)
[project]
name = "api"
version = "0.1.0"
dependencies = ["shared"]

[tool.uv.sources]
shared = { workspace = true }
```

```toml
# Rust — Cargo.toml at the root
[workspace]
resolver = "3"               # Matches edition 2024; without this line Cargo warns and uses "1"
members = ["shared", "api", "cli"]

# Versions that members can share
[workspace.dependencies]
serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
```

```toml
# Rust — api/Cargo.toml
[package]
name = "api"
version = "0.1.0"
edition = "2024"

[dependencies]
shared = { path = "../shared" }   # Another member
serde.workspace = true            # Version and features come from the root
```

> **⚠️ Watch out**: Do not name a member `core`, however natural that feels. Rust's own standard library has
> a crate called `core`, and yours hides it in every crate that depends on yours: `#[tokio::main]`, for example, then stops compiling there.

### Workspace Commands
```bash
# Python (with uv)
uv sync --all-packages            # Install everything
uv run --package api pytest packages/api   # Test just the api package
```

```bash
# Rust
cargo build                       # Build everything
cargo test                        # Test everything
cargo build -p shared             # Build just the shared crate
cargo test -p api                 # Test just the api crate
cargo run -p cli                  # Run the cli program
cargo clippy --workspace          # Lint everything
```

> **Key insight**: Both give you one lock file for the whole repository.
> There are two differences. Cargo is *the* tool, while Python projects may use uv, pants or something else.
> And Cargo checks each crate's own list: if `api` uses `shared` without declaring it, it does not compile.
> In a uv workspace all packages share one environment, so a forgotten dependency can work on
> your machine and fail for your users.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Module Visibility</strong> (click to expand)</summary>

**Challenge, step 1**: Predict which of the lines A, B and C compile and which don't. Then check with `cargo run`.

```rust,compile_fail,E0603
mod kitchen {
    fn secret_recipe() -> &'static str { "42 spices" }  // &'static str = text built into the program
    pub fn menu() -> &'static str { "Today's special" }

    pub mod staff {
        pub fn cook() -> String {
            format!("Cooking with {}", super::secret_recipe())
        }
    }
}

fn main() {
    println!("{}", kitchen::menu());             // Line A
    println!("{}", kitchen::secret_recipe());    // Line B
    println!("{}", kitchen::staff::cook());      // Line C
}
```

**Challenge, step 2**: Remove the line that fails. Then move `kitchen` to its own file and `staff` to another,
without changing `main()`. Which files do you need, and where does each `mod` line go?

<details>
<summary>🔑 Solution</summary>

**Step 1**

- **Line A**: ✅ Compiles — `menu()` is `pub`
- **Line B**: ❌ Compile error — `secret_recipe()` is private to `kitchen`
- **Line C**: ✅ Compiles — `staff` and `cook()` are both `pub`, and `cook()` can access `secret_recipe()` via `super::` (child modules can access their parent's private items)

**Step 2**

```rust,ignore
// src/main.rs
mod kitchen;

fn main() {
    println!("{}", kitchen::menu());
    println!("{}", kitchen::staff::cook());
}

// src/kitchen.rs
pub mod staff;                       // `pub`, or main() cannot reach it

fn secret_recipe() -> &'static str { "42 spices" }
pub fn menu() -> &'static str { "Today's special" }

// src/kitchen/staff.rs
pub fn cook() -> String {
    format!("Cooking with {}", super::secret_recipe())
}
```

The output is the same as before:

```text
Today's special
Cooking with 42 spices
```

**Key takeaway**: Children see their parent's private items; everyone else needs `pub`. Python's `_private` only asks politely. And moving a module to a file changes where the code lives, not its path: `super::` and `kitchen::staff::cook()` stay as they were.

</details>
</details>

***
