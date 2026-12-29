## Installation and Setup

> **What you'll learn:** How to install Rust and its toolchain, how Cargo compares to `uv`, `ruff` and `ty`,
> IDE setup, your first `Hello, world!` program, a daily loop to work in, and how to read a compiler error.
>
> **Difficulty:** 🟢 Beginner

### Installing Rust
```bash
# Install Rust via rustup (Linux/macOS/WSL)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# Windows without WSL: download and run rustup-init.exe from https://rustup.rs

# "cargo: command not found"? Open a new terminal, or run:
source "$HOME/.cargo/env"

# "linker not found"? Rust borrows the system's C linker:
#   macOS:          xcode-select --install
#   Debian/Ubuntu:  sudo apt install build-essential

# Verify installation
rustc --version     # Rust compiler
cargo --version     # Build tool + package manager (like uv)

# Update Rust
rustup update
```

`rustup` manages Rust versions, the way `uv python install` manages Python versions. It also installs the
documentation: `rustup doc` opens it in your browser, no network needed.

### Rust Tools vs Python Tools

This book uses `uv`, `ruff` and `ty` on the Python side. If you use other tools, the last column is for you.

| Purpose | Python | Rust | Older Python tools |
|---------|--------|------|--------------------|
| Run code | `python` (interpreter) | `rustc` (compiler, rarely called directly) | |
| Package manager | `uv` | `cargo` (built-in) | `pip`, `poetry` |
| Project config | `pyproject.toml` | `Cargo.toml` | `setup.py` |
| Lock file | `uv.lock` | `Cargo.lock` | `poetry.lock`, `requirements.txt` |
| Virtual env | `.venv` (uv manages it) | Not needed (deps are per-project) | `venv`, `conda` |
| Formatter | `ruff format` | `rustfmt` (built-in: `cargo fmt`) | `black` |
| Linter | `ruff check` | `clippy` (built-in: `cargo clippy`) | `flake8`, `pylint` |
| Type checker | `ty check` | Built into the compiler (`cargo check`) | `mypy`, `pyright` |
| Test runner | `pytest` | `cargo test` (built-in) | `unittest` |
| Docs | `sphinx` / `mkdocs` | `cargo doc` (built-in) | |
| REPL | `python` / `ipython` | None built in (use the [Rust Playground](https://play.rust-lang.org)) | |

### IDE Setup

**VS Code** (recommended):
```text
Extensions to install:
- rust-analyzer        ← Essential: errors as you type, inferred types, completions
- Even Better TOML     ← Syntax highlighting for Cargo.toml
- CodeLLDB             ← Debugger support

# Python equivalent mapping:
# rust-analyzer ≈ ty in your editor (but every Rust value has a known type)
# cargo clippy  ≈ ruff check (but it also sees types and ownership)
```

***

## Your First Rust Program

### Hello World, Twice

```python
# Python — hello.py, just run it
print("Hello, world!")

# Run:
# uv run hello.py
```

```rust
// Rust — src/main.rs, must be compiled first
fn main() {
    println!("Hello, world!");   // println! is a macro (note the !)
}

// Build and run:
// cargo run
```

### Key Differences for Python Developers

```text
Python:                              Rust:
─────────                            ─────
- No main() needed                   - fn main() is the entry point
- Indentation = blocks               - Curly braces {} = blocks
- print() is a function              - println!() is a macro (the ! matters)
- No semicolons                      - Semicolons end statements
- Type hints are optional            - Types inferred but always known
- Interpreted (run directly)         - Compiled (cargo run does both steps)
- Many errors at runtime             - Many of those at compile time
```

### Creating Your First Project
```bash
# Python                              # Rust
uv init myproject                      cargo new myproject
cd myproject                           cd myproject
uv run myproject                       cargo run
# Hello from myproject!                # Hello, world!
```

Both tools write a small project that already runs:

```text
Python:                                Rust:
myproject/                             myproject/
├── .gitignore                         ├── .gitignore
├── .python-version                    ├── Cargo.toml        (like pyproject.toml)
├── README.md                          └── src/
├── pyproject.toml                         └── main.rs       (entry point)
└── src/
    └── myproject/
        └── __init__.py   (has main())

Added by the first run:                Added by the first run:
├── .venv/                             ├── target/           (build output)
└── uv.lock                            └── Cargo.lock        (like uv.lock)
```

```mermaid
graph LR
    subgraph Python ["Python Project"]
        PP["pyproject.toml"] --- PS["src/"]
        PS --- PM["myproject/"]
        PM --- PI["__init__.py"]
        PP --- PV[".venv/ (auto-generated)"]
    end
    subgraph Rust ["Rust Project"]
        RC["Cargo.toml"] --- RS["src/"]
        RS --- RM["main.rs"]
        RC --- RTG["target/ (auto-generated)"]
    end
    Python ~~~ Rust
    style Python fill:#ffeeba
    style Rust fill:#d4edda
```

Both also start a git repository, unless you are already inside one. In that case they skip `.gitignore` too,
so make sure `target/` is ignored: it gets big.

> **Key insight**: If you know `uv`, you already know the shape of Cargo. The main thing missing is the virtual environment: Rust has nothing to activate and no `__init__.py` to add. Just `Cargo.toml` + `src/`.

***

## The Daily Loop

You will run a handful of commands all day. Here they are beside the ones you know:

| Python | Rust | What it tells you |
|--------|------|-------------------|
| `uv run ty check` | `cargo check` | Do the types fit? In Rust, also: is the memory use safe? |
| `uv run myproject` | `cargo run` | Does it do what you wanted? |
| `uv run pytest` | `cargo test` | Does it still do what you wanted? |
| `uv run ruff check` | `cargo clippy` | Is there a better way to write this? |
| `uv run ruff format` | `cargo fmt` | Nothing, it just tidies up |

On the Python side, first add the tools with `uv add --dev pytest ruff ty`. On the Rust side they came with `rustup`.

`cargo check` is the one to make a habit. It finds nearly every compile error but skips building the program,
so it is faster than `cargo build`. Write a few lines, check, fix, repeat.

> **Key insight**: In Python you can skip `ty check` and the program still runs. In Rust you cannot: `cargo run` does the same checks first, and refuses to build if they fail.

### Your First Compiler Error

Let's break something on purpose. This is fine in Python, but not in Rust:

```python
# Python — any variable can change
count = 0
count += 1
print(f"count: {count}")  # count: 1
```

```rust,compile_fail,E0384
fn main() {
    let count = 0;
    count += 1;
    println!("count: {count}");
}
```

`cargo check` answers:

```text
error[E0384]: cannot assign twice to immutable variable `count`
 --> src/main.rs:3:5
  |
2 |     let count = 0;
  |         ----- first assignment to `count`
3 |     count += 1;
  |     ^^^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
2 |     let mut count = 0;
  |         +++

For more information about this error, try `rustc --explain E0384`.
```

Read it in this order:

1. **The first line** says what is wrong. Variables in Rust cannot change unless you ask for it.
2. **The `-->` line** says where: file, line, column.
3. **The `^^^^` marks** point at the problem. The `----` marks point at the code that explains it.
4. **The `help:` part** often contains the fix. Here the `+++` shows what to add: `mut`.
5. **`rustc --explain E0384`** prints a longer explanation with examples, also offline.

With several errors, start at the top. A Python traceback puts the important line last; Rust puts it first,
and later errors are often caused by the first one.

> **Key insight**: A compiler error is not a failed exam. It is a code review that arrives before the bug does.

***

## Cargo vs uv

### Project Configuration

```toml
# Python — pyproject.toml
[project]
name = "myproject"
version = "0.1.0"
requires-python = ">=3.15"
dependencies = [
    "requests>=2.34",
    "pydantic>=2.0",
]

[dependency-groups]
dev = ["pytest", "ruff", "ty"]
```

```toml
# Rust — Cargo.toml
[package]
name = "myproject"
version = "0.1.0"
edition = "2024"          # Language edition (not the compiler version)

[dependencies]
reqwest = "0.13"          # HTTP client (like requests)
serde = { version = "1.0", features = ["derive"] }  # (De)serialization (pydantic's parsing, not its validators)

[dev-dependencies]
# Test dependencies — not part of your finished program
# (No pytest, ruff or ty here: `cargo test`, clippy and the compiler cover those)
```

Two lines need a word:

- **`edition`** picks a version of the language rules. Newer compilers still build older editions, so old projects keep working. The nearest match for `requires-python` is a separate, optional key: `rust-version = "1.101"`.
- **`"1.0"`** means "1.0 or newer, but below 2.0". Cargo will not jump to a new major version by itself. For versions starting with 0, the second number counts as major: `"0.13"` stays below 0.14.

### Common Cargo Commands
```bash
# Python                           # Rust
uv add requests                    cargo add reqwest      # build warns until you use it
uv add --dev pytest                cargo add --dev some_crate
uv sync                            cargo build            # also fetches missing deps
uv lock --upgrade                  cargo update           # newer versions, within the allowed range
uv run ty check                    cargo check
uv run ruff check                  cargo clippy
uv run ruff format                 cargo fmt
uv run pytest                      cargo test
uv run myproject                   cargo run
python -c "..."                    # No equivalent — use cargo run or tests

# Rust-specific:
cargo build --release              # Optimized: slower to compile, often many times faster to run
cargo doc --open                   # Generate and browse docs for your code and its deps
```

If you come from pip: `cargo add` also writes the dependency to `Cargo.toml`, so there is no `pip install`
followed by "now remember to update `requirements.txt`". Poetry users will find that familiar.

***

## Keywords You Will Meet First

You do not need to learn these now. Come back when one of them surprises you in the next three chapters.

| Rust | Python | What to know | Chapter |
|------|--------|--------------|---------|
| `let` | `x = 1` | Declares a variable; it cannot change | [3](ch03-built-in-types-and-variables.md) |
| `let mut` | `x = 1` | Declares a variable that can change | [3](ch03-built-in-types-and-variables.md) |
| `const` | `MAX_SIZE = 1024` | A real constant, not just a naming habit | [3](ch03-built-in-types-and-variables.md) |
| `as` | `int(x)`, `float(x)` | Converts between number types (not the `as` of `import`) | [3](ch03-built-in-types-and-variables.md) |
| `true` / `false` | `True` / `False` | Lowercase | [3](ch03-built-in-types-and-variables.md) |
| `if` / `else` | `if` / `else` | `elif` is spelled `else if` | [5](ch05-control-flow.md) |
| `match` | `match` | Must cover every case | [5](ch05-control-flow.md) |
| `for` / `in` | `for` / `in` | Works much the same | [5](ch05-control-flow.md) |
| `while` | `while` | Works the same | [5](ch05-control-flow.md) |
| `loop` | `while True:` | Repeats until `break` | [5](ch05-control-flow.md) |
| `break` / `continue` | `break` / `continue` | Work the same | [5](ch05-control-flow.md) |
| `fn` | `def` | Declares a function | [5](ch05-control-flow.md) |
| `return` | `return` | Mostly for leaving early | [5](ch05-control-flow.md) |

Others, such as `struct`, `enum`, `trait` and `move`, are explained in the chapters that need them.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: First Rust Program</strong> (click to expand)</summary>

**Challenge**: Create a new Rust project and write a program that:
1. Declares a variable `name` with your name
2. Declares a mutable variable `count` starting at 0
3. Uses a `for` loop over `1..=5` (Python's `range(1, 6)`) to increment `count` and print `"Hello, {name}! (count: {count})"`
4. After the loop, prints whether `count` is even or odd using `match`

Run `cargo check` after each step. When it works, break it:

5. Delete the last case of your `match` and run `cargo check`. What does the compiler want, and why?

**Hint**: `match` looks like Python's, with `=>` instead of `:` and no `case`. The catch-all is `_`, as in Python.

<details>
<summary>🔑 Solution</summary>

```bash
cargo new hello_rust && cd hello_rust
```

```rust
// src/main.rs
fn main() {
    let name = "Pythonista";
    let mut count = 0;

    for _ in 1..=5 {
        count += 1;
        println!("Hello, {name}! (count: {count})");
    }

    let parity = match count % 2 {
        0 => "even",
        _ => "odd",
    };
    println!("Final count {count} is {parity}");
}
```

Without the `_` line, step 5 gives this error (shortened):

```text
error[E0004]: non-exhaustive patterns: `i32::MIN..=-1_i32` and `1_i32..=i32::MAX` not covered
  --> src/main.rs:10:24
   |
10 |     let parity = match count % 2 {
   |                        ^^^^^^^^^ patterns `i32::MIN..=-1_i32` and `1_i32..=i32::MAX` not covered
```

A `match` must cover every value the type can hold. You know that `count % 2` is never 7, but the compiler
only looks at the type, and that is a whole number. The `_` case covers the rest.

**Key takeaways**:
- `let` is immutable by default (you need `mut` to change `count`)
- `1..=5` includes the 5; `1..5` would stop at 4, like Python's `range(1, 5)`
- `match` returns a value, so you can assign it to a variable
- No `if __name__ == "__main__"` — just `fn main()`

</details>
</details>

***
