## The Case for Rust for Python Developers

> **What you'll learn:** Why Python developers are adopting Rust, what teams that switched report (Dropbox, Discord, Pydantic),
> when Rust is the right choice vs staying with Python, and the core philosophical differences between the two languages.
>
> **Difficulty:** 🟢 Beginner

### Performance: Interpreted vs Compiled

Python is famously slow for CPU-bound work. Rust provides C-level performance
with a high-level feel. Both programs below do exactly the same work.

```python
# Python — one million calls, run by the interpreter
import time


def fibonacci(n: int) -> int:
    if n <= 1:
        return n
    a, b = 0, 1
    for _ in range(2, n + 1):
        a, b = b, a + b
    return b

start = time.perf_counter()
results = [fibonacci(n % 30) for n in range(1_000_000)]
elapsed = time.perf_counter() - start
print(f"Sum: {sum(results)}, elapsed: {elapsed:.4f}s")
```

```rust
// Rust — the same million calls, compiled to machine code
use std::time::Instant;

fn fibonacci(n: u64) -> u64 {
    if n <= 1 {
        return n;
    }
    let (mut a, mut b) = (0, 1);
    for _ in 2..=n {
        (a, b) = (b, a + b);
    }
    b
}

fn main() {
    let start = Instant::now();
    let results: Vec<u64> = (0..1_000_000).map(|n| fibonacci(n % 30)).collect();
    let elapsed = start.elapsed();
    let sum: u64 = results.iter().sum();
    println!("Sum: {sum}, elapsed: {elapsed:.2?}");
}
```

> **Try it**: Run both and compare on your own machine. Use release mode for Rust
> (`cargo run --release`); a plain `cargo run` skips the optimizations.
>
> **Why the difference?** CPython checks types while the program runs, and works with
> integers as objects on the heap. Rust knows every type in advance, so `fibonacci`
> compiles to plain machine instructions, much like the code a C compiler would produce.

### Memory Safety Without a Garbage Collector

CPython frees most objects through reference counting, but objects that point at each other
need a second mechanism, the cycle collector, and you don't control when it runs. Rust has no
collector: memory is freed at a point you can see in the code.

```python
# Python — circular reference that ref counting alone can't free
class Node:
    def __init__(self, value: str) -> None:
        self.value = value
        self.parent: Node | None = None
        self.children: list[Node] = []

    def add_child(self, child: Node) -> None:
        self.children.append(child)
        child.parent = self  # Circular reference!

# These two nodes reference each other — ref count never reaches 0.
# CPython's cycle collector will *eventually* clean them up,
# but it runs on its own schedule, and it costs some extra work.
root = Node("root")
child = Node("child")
root.add_child(child)
```

```rust
// Rust — each node owns its children, so this design cannot form a cycle
struct Node {
    value: String,
    children: Vec<Node>,  // Children are OWNED by their parent
}

impl Node {
    fn new(value: &str) -> Self {
        Node {
            value: value.to_string(),
            children: Vec::new(),
        }
    }

    fn add_child(&mut self, child: Node) {  // `&mut self` = may change self, see Ch. 7
        self.children.push(child);  // Ownership transfers here
    }
}

fn main() {
    let mut root = Node::new("root");
    let child = Node::new("child");
    root.add_child(child);
    println!("{} has {} child: {}", root.value, root.children.len(), root.children[0].value);
}   // root ends here, and all its children are freed with it. No GC.
```

> **Key insight**: In Rust, the child doesn't hold a reference back to the parent.
> If you truly need cross-references (like a graph), you use explicit mechanisms
> like `Rc<RefCell<T>>` or indices — making the complexity visible and intentional.
> Cycles built that way can still leak, but they are hard to create by accident.

> 📌 **See also**: [Ch. 6 — Ownership and Borrowing](ch06-ownership-and-borrowing.md) explains who owns what, and why.

***

## Common Python Pain Points That Rust Addresses

### 1. Runtime Type Errors

A classic Python production bug: passing the wrong type to a function.
Type hints help, but they aren't enforced when the program runs.

```python
# Python — type hints are suggestions, not rules
import json


def process_user(user_id: int, name: str) -> dict:
    return {"id": user_id, "name": name.upper()}

# A type checker (ty, mypy) flags this line, but Python runs it anyway:
print(process_user(None, "Alice"))      # Silently stores None as the id

# json.loads returns Any, so even the type checker can't catch this one:
data = json.loads('{"id": "oops", "name": "Ann"}')
print(process_user(data["id"], data["name"]))  # Silently stores "oops" as the id

process_user("not-a-number", 42)        # 💥 AttributeError: 'int' object has no attribute 'upper'
```

```rust
// Rust — the compiler checks every call before the program runs
use serde::Deserialize;  // serde is a library for reading JSON and other formats

#[derive(Debug)]  // Lets us print a User with {:?}
struct User {
    id: i64,
    name: String,
}

fn process_user(user_id: i64, name: &str) -> User {
    User {
        id: user_id,
        name: name.to_uppercase(),
    }
}

#[derive(Deserialize)]
struct UserInput {
    id: i64,      // Must be a number in the JSON
    name: String, // Must be a string in the JSON
}

fn main() {
    println!("{:?}", process_user(1, "Alice"));
    // process_user(None, "Alice");         // ❌ Compile error: expected `i64`, found `Option<_>`
    // process_user("not-a-number", "Bob"); // ❌ Compile error: expected `i64`, found `&str`

    // JSON arrives while the program runs, so it is checked right where it enters:
    let json = r#"{"id": "oops", "name": "Ann"}"#;
    let input: Result<UserInput, _> = serde_json::from_str(json);
    match input {
        Ok(user) => println!("{:?}", process_user(user.id, &user.name)),
        Err(e) => println!("Rejected: {e}"),  // ✅ This runs: "oops" is not a number
    }
}
```

### 2. None: The Billion Dollar Mistake (Python Edition)

`None` can appear anywhere a value is expected. A type checker can warn you, but Python itself
does nothing to prevent `AttributeError: 'NoneType' object has no attribute ...`.

```python
# Python — None sneaks in unless you remember to check
def find_user(user_id: int) -> dict | None:
    users = {1: {"name": "Alice"}, 2: {"name": "Bob"}}
    return users.get(user_id)

user = find_user(999)        # Returns None

# You can handle it...
if user is None:
    print("User not found")
else:
    print(user["name"])

# ...or give a default:
name = user["name"] if user is not None else "Unknown"
print(name)

# But nothing stops you from forgetting:
print(user["name"])          # 💥 TypeError: 'NoneType' object is not subscriptable
```

```rust
// Rust — a missing value must be handled before you can use it
struct User {
    name: String,
}

fn find_user(user_id: i64) -> Option<User> {
    match user_id {
        1 => Some(User { name: "Alice".to_string() }),
        2 => Some(User { name: "Bob".to_string() }),
        _ => None,
    }
}

fn main() {
    // You can handle it...
    match find_user(999) {
        Some(user) => println!("{}", user.name),
        None => println!("User not found"),
    }

    // ...or give a default:
    let name = find_user(999)
        .map(|user| user.name)
        .unwrap_or("Unknown".to_string());
    println!("{name}");

    // But you can't forget:
    // let user = find_user(999);
    // println!("{}", user.name);  // ❌ Compile error: no field `name` on type `Option<User>`
}
```

> **Try it**: Remove the `//` from the last two lines and read what the compiler tells you.
> It names the problem, the line, and often the fix.

### 3. The GIL: Python's Concurrency Ceiling

Python's Global Interpreter Lock means threads don't run Python code in parallel.
Threads still help with I/O-bound work, but CPU-bound work needs separate processes or interpreters
(which mostly copy data between them) or C extensions. To be precise: the default build of Python
still has a GIL; a separate [free-threaded build](https://docs.python.org/3/howto/free-threading-python.html) removes it.

```python
# Python — threads DON'T speed up CPU work because of the GIL (default build)
import time
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor


def cpu_work(n: int) -> int:
    return sum(i * i for i in range(n))

if __name__ == "__main__":
    start = time.perf_counter()
    with ThreadPoolExecutor(4) as pool:
        results = list(pool.map(cpu_work, [3_000_000] * 4))
    # No faster than four calls in a row: only one thread runs Python code at a time
    print(f"4 threads:   {time.perf_counter() - start:.2f}s, {results}")

    # Processes do run in parallel, but data is pickled to travel between them:
    start = time.perf_counter()
    with ProcessPoolExecutor(4) as pool:
        results = list(pool.map(cpu_work, [3_000_000] * 4))
    print(f"4 processes: {time.perf_counter() - start:.2f}s, {results}")
```

```rust
// Rust — threads run in parallel, no GIL, no pickling
use std::thread;
use std::time::Instant;

fn cpu_work(n: u64) -> u64 {
    (0..n).map(|i| i * i).sum()
}

fn main() {
    let start = Instant::now();
    let handles: Vec<_> = (0..4)
        .map(|_| thread::spawn(|| cpu_work(3_000_000)))
        .collect();

    let results: Vec<u64> = handles.into_iter()
        .map(|h| h.join().unwrap())
        .collect();

    // With four free CPU cores, all four calls run at the same time
    println!("4 threads: {:.2?}, {results:?}", start.elapsed());
}
```

> **With Rayon** (Rust's parallel iterator library), parallelism is even simpler:
> ```rust
> use rayon::prelude::*;
> # fn cpu_work(n: u64) -> u64 { (0..n).map(|i| i * i).sum() }
> # fn main() {
> let inputs = vec![3_000_000; 4];
> let results: Vec<u64> = inputs.par_iter().map(|&n| cpu_work(n)).collect();
> # assert_eq!(results.len(), 4);
> # }
> ```

### 4. Deployment and Distribution Pain

Python deployment has many moving parts: virtual environments, system Python conflicts,
C extension wheels, and Docker images that carry a full Python runtime.
Tools like `uv` make this much easier, but the target machine still needs Python and your packages.

```python
# Python deployment checklist:
# 1. Which Python version? 3.12? 3.13? 3.14? 3.15?
# 2. Virtual environment and lock file: uv, poetry, pip + venv?
# 3. C extensions: is there a wheel for this platform, or do you need a compiler?
# 4. System dependencies: libssl, libffi, etc.?

# Dockerfile: Python + your packages + your code
# FROM python:3.15-slim
# RUN pip install uv
# WORKDIR /app
# COPY . .
# RUN uv sync --locked --no-dev
# CMD ["uv", "run", "--no-sync", "app.py"]
```

```rust
// Rust deployment checklist:
// 1. cargo build --release → one binary, no Rust needed on the target machine
// 2. Build for the same operating system and CPU as the target

// A normal Linux build still uses the system's C library (libc).
// The musl target builds that in too, so the binary needs nothing else:
//   rustup target add x86_64-unknown-linux-musl
//   cargo build --release --target x86_64-unknown-linux-musl

// Dockerfile: just your binary, in an otherwise empty image
// FROM scratch
// COPY target/x86_64-unknown-linux-musl/release/my_app /my_app
// CMD ["/my_app"]
```

***

## When to Choose Rust Over Python

### Choose Rust When:
- **Performance is critical**: Data pipelines, real-time processing, compute-heavy services
- **Correctness matters**: Financial systems, safety-critical code, protocol implementations
- **Deployment simplicity**: Single binary, no language runtime to install
- **Low-level control**: Hardware interaction, OS integration, embedded systems
- **True concurrency**: CPU-bound parallelism without GIL workarounds
- **Memory efficiency**: Services that hold a lot of data in memory
- **Long-running services**: Where predictable latency matters (no GC pauses)

### Stay with Python When:
- **Rapid prototyping**: Exploratory data analysis, scripts, one-off tools
- **ML/AI workflows**: PyTorch, TensorFlow, scikit-learn ecosystem
- **Glue code**: Connecting APIs, data transformation scripts
- **Team expertise**: When Rust learning curve doesn't justify benefits
- **Time to market**: When development speed trumps execution speed
- **Interactive work**: Jupyter notebooks, REPL-driven development
- **Scripting**: Automation, sys-admin tasks, quick utilities

### Consider Both (Hybrid Approach with PyO3):
- **Compute-heavy code in Rust**: Called from Python via PyO3/maturin
- **Business logic and orchestration in Python**: Familiar, productive
- **Gradual migration**: Identify hotspots, replace with Rust extensions
- **Best of both**: Python's ecosystem + Rust's performance

***

## Real-World Impact

You may already use Rust every day: the Python tools [uv](https://github.com/astral-sh/uv),
[ruff](https://github.com/astral-sh/ruff) and [ty](https://github.com/astral-sh/ty) are written in it.
Three teams that wrote about their move to Rust:

- **Pydantic V2**: V1 was Python code compiled with Cython. V2 moved validation into a Rust core, connected
  to Python with PyO3. While V2 was still
  being built (July 2022), the team measured it as
  [between 4x and 50x faster than V1.9.1](https://pydantic.dev/docs/validation/2.0/blog/pydantic-v2/),
  and about 17x for a model with common fields.
- **Dropbox**: The desktop sync engine was rewritten in Rust. The team calls Rust
  [a "force multiplier"](https://dropbox.tech/infrastructure/rewriting-the-heart-of-our-sync-engine)
  and says its ergonomics and focus on correctness helped more than its performance.
- **Discord**: The service that tracks which messages you have read moved from Go (not Python) to Rust. Go's garbage
  collector caused latency spikes about every two minutes;
  [the Rust version had none](https://discord.com/blog/why-discord-is-switching-from-go-to-rust).

### Why This Matters for Python Developers:
1. **Complementary skills**: Rust and Python solve different problems
2. **PyO3 bridge**: Write Rust extensions callable from Python (Ch. 19)
3. **Performance understanding**: Learn why Python is slow and how to fix hotspots
4. **Correctness habits**: Thinking about ownership and missing values improves your Python too

***

## Language Philosophy Comparison

### Python Philosophy
- **Readability counts**: Clean syntax, "one obvious way to do it"
- **Batteries included**: Extensive standard library, rapid prototyping
- **Duck typing**: "If it walks like a duck and quacks like a duck..."
- **Developer velocity**: Optimize for writing speed, not execution speed
- **Dynamic everything**: Modify classes at runtime, monkey-patching, metaclasses

### Rust Philosophy
- **Performance without sacrifice**: High-level code that compiles to fast machine code
- **Correctness first**: If it compiles, entire categories of bugs are impossible
- **Explicit over implicit**: Little hidden behavior, no automatic number conversions
- **Ownership**: Every value has one owner by default — memory, files, sockets
- **Fearless concurrency**: The type system prevents data races at compile time

```mermaid
graph LR
    subgraph PY["🐍 Python"]
        direction TB
        PY_CODE["Your Code"] --> PY_INTERP["Interpreter — CPython VM"]
        PY_INTERP --> PY_GC["Garbage Collector — ref count + GC"]
        PY_GC --> PY_GIL["GIL — one thread at a time (default build)"]
        PY_GIL --> PY_OS["OS / Hardware"]
    end

    PY ~~~ RS
    subgraph RS["🦀 Rust"]
        direction TB
        RS_CODE["Your Code"] --> RS_NONE["Machine code — no interpreter"]
        RS_NONE --> RS_OWN["Ownership — compile-time, zero-cost"]
        RS_OWN --> RS_THR["Native threads — true parallelism"]
        RS_THR --> RS_OS["OS / Hardware"]
    end

    style PY_INTERP fill:#fff3e0,color:#000,stroke:#e65100
    style PY_GC fill:#fff3e0,color:#000,stroke:#e65100
    style PY_GIL fill:#ffcdd2,color:#000,stroke:#c62828
    style RS_NONE fill:#c8e6c9,color:#000,stroke:#2e7d32
    style RS_OWN fill:#c8e6c9,color:#000,stroke:#2e7d32
    style RS_THR fill:#c8e6c9,color:#000,stroke:#2e7d32
```

***

## Quick Reference: Rust vs Python

| **Concept** | **Python** | **Rust** | **Key Difference** |
|-------------|-----------|----------|-------------------|
| Typing | Dynamic (`duck typing`) | Static (compile-time) | Errors caught before runtime |
| Memory | Garbage collected (ref counting + cycle GC) | Ownership system | Zero-cost, deterministic cleanup |
| None/null | `None` anywhere | `Option<T>` | Compile-time None safety |
| Error handling | `raise`/`try`/`except` | `Result<T, E>` | Expected failures are visible in the return type |
| Mutability | Mutable by default (lists, dicts, objects) | Immutable by default | Opt-in to mutation |
| Speed | Interpreted | Compiled (C/C++ speed) | Biggest gap in CPU-bound code |
| Concurrency | GIL limits threads (default build) | No GIL, `Send`/`Sync` traits | Parallel threads, data races rejected at compile time |
| Dependencies | `uv add` (or `pip`, `poetry`) | `cargo add` | Cargo comes with Rust |
| Build system | `uv build` (or setuptools, hatch) | `cargo build` | One standard tool |
| Packaging | `pyproject.toml` | `Cargo.toml` | Similar declarative config |
| REPL | `python` interactive | No REPL (use tests/`cargo run`) | Compile-first workflow |
| Type annotations | Optional, not enforced at run time | Required in function signatures, mostly inferred elsewhere | Types are not decorative |

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Mental Model Check</strong> (click to expand)</summary>

**Challenge**: For each Python snippet, predict what Rust would require differently. Don't write code — just describe the constraint.

1. `x = [1, 2, 3]; y = x; x.append(4)` — What happens in Rust?
2. `data = None; print(data.upper())` — How does Rust prevent this?
3. `import threading; shared = []; threading.Thread(target=shared.append, args=(1,)).start()` — What does Rust demand?

<details>
<summary>🔑 Solution</summary>

1. **Ownership move**: `let y = x;` moves the list to `y`, so `x.push(4)` is a compile error. Use `let y = x.clone();` for a second list. Borrowing with `let y = &x;` works only if you stop using `y` before the push. And `x` must be declared with `let mut` to change at all.
2. **No null**: `data` can't be missing unless its type says so: `Option<String>`. You must then deal with both cases, for example with `match` or `if let`. (`.unwrap()` also compiles, but it panics on `None`.)
3. **Say who owns it**: Rust won't compile threads that change the same list without protection. You move the list into the thread, lend it to a scoped thread, or share it with `Arc<Mutex<Vec<i32>>>`. With a `Mutex`, you can't reach the list without taking the lock.

**Key takeaway**: Rust shifts many runtime failures to compile-time errors. The "friction" you feel is the compiler catching real bugs.

</details>
</details>

***


