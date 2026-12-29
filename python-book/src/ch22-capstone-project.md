## Capstone Project: Build a CLI Task Manager

> **What you'll learn:** Tie together everything from the course by building a complete Rust CLI application
> that a Python developer would typically write with `argparse` + `json` + `pathlib`.
>
> **Difficulty:** 🔴 Advanced

This capstone project uses concepts from most of the book:
- **Ch. 2**: Cargo (`cargo new`, `cargo add`, `cargo run`)
- **Ch. 3 and 4**: Types, variables and strings
- **Ch. 5**: Control flow and functions
- **Ch. 6**: Ownership and borrowing (passing references)
- **Ch. 7**: Structs and methods (`Task`, `Task::new`)
- **Ch. 8**: Enums and pattern matching (priorities, commands)
- **Ch. 9**: Collections (`Vec`)
- **Ch. 10**: Error handling (`Result`, `?`)
- **Ch. 11**: Crates and modules (`serde`, one file per job)
- **Ch. 12**: Traits (`Display`, derives)
- **Ch. 13**: Type conversions (`FromStr`, `.into()`)
- **Ch. 14**: Closures and iterators (filtering, mapping)
- **Ch. 16**: Testing

> 💡 **Want a warm-up first?** The `capstone` exercises in the [Practice](#practice) list at the end build a smaller program, an expense tracker,
> in five steps with tests and hints. After that you can build `rustdo` with much less help.

***

## The Project: `rustdo`

A command-line task manager (like Python's `todo.txt` tools) that stores tasks in a JSON file.

### Python Equivalent (what you'd write in Python)

```python
"""A simple CLI task manager — the Python version."""
import json
from dataclasses import asdict, dataclass, field
from datetime import datetime
from enum import StrEnum  # Python 3.11+
from pathlib import Path

TASK_FILE = Path.home() / ".rustdo.json"

class Priority(StrEnum):
    LOW = "low"
    MEDIUM = "medium"
    HIGH = "high"

def now() -> str:
    return datetime.now().isoformat(timespec="seconds")

@dataclass
class Task:
    id: int
    title: str
    priority: Priority
    done: bool = False
    created: str = field(default_factory=now)

def load_tasks() -> list[Task]:
    if not TASK_FILE.exists():
        return []
    data = json.loads(TASK_FILE.read_text())
    return [Task(**{**t, "priority": Priority(t["priority"])}) for t in data]

def save_tasks(tasks: list[Task]) -> None:
    TASK_FILE.write_text(json.dumps([asdict(t) for t in tasks], indent=2))

# Commands: add, list, done, remove, stats
# ... (you know how this goes in Python)
```

### Your Rust Implementation

Build this step-by-step. Each step maps to concepts from specific chapters, and each one
ends with a `cargo build`, so the compiler can help you early.

***

## Step 0: Create the Project (Ch. 2, 11)

```bash
cargo new rustdo
cd rustdo
cargo add serde --features derive    # derive gives you #[derive(Serialize, Deserialize)]
cargo add serde_json chrono dirs
```

`Cargo.toml` now looks like this (`cargo add` writes longer version numbers, which is fine):

```toml
[package]
name = "rustdo"
version = "0.1.0"
edition = "2024"

[dependencies]
chrono = "0.4"
dirs = "7"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

> **Python equivalent**: This is your `pyproject.toml` with `[project.dependencies]`, and `cargo add` is like `uv add`.

You will create one file per job, all next to the `main.rs` that Cargo made:

```text
rustdo/
├── Cargo.toml
└── src/
    ├── main.rs       # Step 5: starts the program
    ├── task.rs       # Step 1: the data model
    ├── storage.rs    # Step 2: load and save JSON
    ├── command.rs    # Step 3: parse the arguments
    └── actions.rs    # Step 4: what each command does
```

> **⚠️ Cargo only compiles files it knows about.** A new file does nothing until `main.rs` has a
> `mod` line for it (Ch. 11). Forget the line, and `cargo build` succeeds without looking at your code.

***

## Step 1: Define the Data Model (Ch. 7, 8, 12, 13)

```rust
// src/task.rs
use std::fmt;
use std::str::FromStr;
use serde::{Deserialize, Serialize};
use chrono::Local;

/// Task priority — maps to Python's Priority(StrEnum)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low,
    Medium,
    High,
}

// Display trait (Python's __str__)
impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Priority::Low => write!(f, "low"),
            Priority::Medium => write!(f, "medium"),
            Priority::High => write!(f, "high"),
        }
    }
}

// FromStr trait (parsing "high" → Priority::High)
impl FromStr for Priority {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "low" | "l" => Ok(Priority::Low),
            "medium" | "med" | "m" => Ok(Priority::Medium),
            "high" | "h" => Ok(Priority::High),
            other => Err(format!("unknown priority: '{other}' (use low/medium/high)")),
        }
    }
}

/// A single task — maps to Python's Task class
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub priority: Priority,
    pub done: bool,
    pub created: String,
}

impl Task {
    pub fn new(id: u32, title: String, priority: Priority) -> Self {
        Self {
            id,
            title,
            priority,
            done: false,
            created: Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
        }
    }
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = if self.done { "✅" } else { "⬜" };
        let priority_icon = match self.priority {
            Priority::Low => "🟢",
            Priority::Medium => "🟡",
            Priority::High => "🔴",
        };
        write!(f, "{} {} [{}] {} ({})", status, self.id, priority_icon, self.title, self.created)
    }
}
```

> **Python comparison**: In Python you'd use `@dataclass` + `StrEnum`. In Rust, `derive` gives you serialization, copying and comparison for free. `Display` and `FromStr` you write yourself, like `__str__`.

**Checkpoint**: add `mod task;` as the first line of `src/main.rs` and run `cargo build`. Warnings
such as `never used` are normal until Step 5. Errors are not: fix them before you go on.

***

## Step 2: Storage Layer (Ch. 6, 10)

```rust
// src/storage.rs
use std::fs;
use std::path::PathBuf;
use crate::task::Task;

/// Get the path to the task file (~/.rustdo.json)
fn task_file_path() -> PathBuf {
    let home = dirs::home_dir().expect("Could not determine home directory");
    home.join(".rustdo.json")
}

/// Load tasks from disk — returns empty Vec if file doesn't exist
pub fn load_tasks() -> Result<Vec<Task>, Box<dyn std::error::Error>> {
    let path = task_file_path();
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(&path)?;  // ? propagates io::Error
    let tasks: Vec<Task> = serde_json::from_str(&content)?;  // ? propagates serde error
    Ok(tasks)
}

/// Save tasks to disk
pub fn save_tasks(tasks: &[Task]) -> Result<(), Box<dyn std::error::Error>> {
    let path = task_file_path();
    let json = serde_json::to_string_pretty(tasks)?;
    fs::write(&path, json)?;
    Ok(())
}
# mod task {
#     #[derive(serde::Serialize, serde::Deserialize)]
#     pub struct Task { pub id: u32 }
# }
# fn main() {}
```

> **Python comparison**: Python uses `Path.read_text()` + `json.loads()`. Rust uses `fs::read_to_string()` + `serde_json::from_str()`. Note the `?` — every error is explicit and propagated. The two calls fail with different error types, and `Box<dyn Error>` can hold both (Ch. 10).

**Checkpoint**: add `mod storage;` to `main.rs` and run `cargo build`.

***

## Step 3: Command Enum (Ch. 8, 13)

```rust
// src/command.rs
use crate::task::Priority;

/// All possible commands — one enum variant per action
pub enum Command {
    Add { title: String, priority: Priority },
    List { show_done: bool },
    Done { id: u32 },
    Remove { id: u32 },
    Stats,
    Help,
}

impl Command {
    /// Parse command-line arguments into a Command
    /// (In production, you'd use `clap` — this is educational)
    pub fn parse(args: &[String]) -> Result<Self, String> {
        match args.first().map(|s| s.as_str()) {
            Some("add") => {
                let title = args.get(1)
                    .ok_or("usage: rustdo add <title> [priority]")?
                    .clone();
                let priority = match args.get(2) {
                    Some(p) => p.parse::<Priority>()?,   // calls our from_str
                    None => Priority::Medium,
                };
                Ok(Command::Add { title, priority })
            }
            Some("list") => match args.get(1).map(|s| s.as_str()) {
                None => Ok(Command::List { show_done: false }),
                Some("--all") => Ok(Command::List { show_done: true }),
                Some(other) => Err(format!("unknown option: '{other}' (did you mean --all?)")),
            },
            Some("done") => {
                let id: u32 = args.get(1)
                    .ok_or("usage: rustdo done <id>")?
                    .parse()
                    .map_err(|_| "id must be a number")?;
                Ok(Command::Done { id })
            }
            Some("remove") => {
                let id: u32 = args.get(1)
                    .ok_or("usage: rustdo remove <id>")?
                    .parse()
                    .map_err(|_| "id must be a number")?;
                Ok(Command::Remove { id })
            }
            Some("stats") => Ok(Command::Stats),
            Some("help") | None => Ok(Command::Help),
            Some(other) => Err(format!("unknown command: '{other}' (try: rustdo help)")),
        }
    }
}
# mod task {
#     pub enum Priority { Medium }
#     impl std::str::FromStr for Priority {
#         type Err = String;
#         fn from_str(_: &str) -> Result<Self, String> { Ok(Priority::Medium) }
#     }
# }
# fn main() {}
```

> **Python comparison**: Python uses `argparse` or `click`. This hand-rolled parser shows how `match` on patterns replaces Python's if/elif chains. For real projects, use the `clap` crate.

**Checkpoint**: add `mod command;` to `main.rs` and run `cargo build`.

***

## Step 4: Business Logic (Ch. 6, 9, 14)

```rust
# mod actions {
// src/actions.rs
use crate::task::{Task, Priority};
use crate::storage;

pub fn add_task(title: String, priority: Priority) -> Result<(), Box<dyn std::error::Error>> {
    let mut tasks = storage::load_tasks()?;
    let next_id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    let task = Task::new(next_id, title, priority);   // title moves into the task
    println!("Added: {task}");
    tasks.push(task);
    storage::save_tasks(&tasks)?;
    Ok(())
}

pub fn list_tasks(show_done: bool) -> Result<(), Box<dyn std::error::Error>> {
    let tasks = storage::load_tasks()?;
    let filtered: Vec<&Task> = tasks.iter()
        .filter(|t| show_done || !t.done)   // Iterator + closure (Ch. 14)
        .collect();

    if filtered.is_empty() {
        println!("No tasks! 🎉");
        return Ok(());
    }

    for task in &filtered {
        println!("  {task}");   // Uses Display trait (Ch. 12)
    }
    println!("\n{} task(s) shown", filtered.len());
    Ok(())
}

pub fn complete_task(id: u32) -> Result<(), Box<dyn std::error::Error>> {
    let mut tasks = storage::load_tasks()?;
    let task = tasks.iter_mut()
        .find(|t| t.id == id)                // Iterator::find (Ch. 14)
        .ok_or(format!("No task with id {id}"))?;
    task.done = true;
    println!("Completed: {task}");
    storage::save_tasks(&tasks)?;
    Ok(())
}

pub fn remove_task(id: u32) -> Result<(), Box<dyn std::error::Error>> {
    let mut tasks = storage::load_tasks()?;
    let len_before = tasks.len();
    tasks.retain(|t| t.id != id);            // Vec::retain (Ch. 9)
    if tasks.len() == len_before {
        return Err(format!("No task with id {id}").into());
    }
    println!("Removed task {id}");
    storage::save_tasks(&tasks)?;
    Ok(())
}

pub fn show_stats() -> Result<(), Box<dyn std::error::Error>> {
    let tasks = storage::load_tasks()?;
    let total = tasks.len();
    let done = tasks.iter().filter(|t| t.done).count();
    let pending = total - done;

    // Count per priority using iterators (Ch. 14)
    let high = tasks.iter().filter(|t| !t.done && t.priority == Priority::High).count();
    let medium = tasks.iter().filter(|t| !t.done && t.priority == Priority::Medium).count();
    let low = tasks.iter().filter(|t| !t.done && t.priority == Priority::Low).count();

    println!("📊 Task Statistics");
    println!("   Total:   {total}");
    println!("   Done:    {done} ✅");
    println!("   Pending: {pending}");
    println!("   🔴 High:   {high}");
    println!("   🟡 Medium: {medium}");
    println!("   🟢 Low:    {low}");
    Ok(())
}
# }
# mod task {
#     #[derive(PartialEq)]
#     pub enum Priority { Low, Medium, High }
#     pub struct Task { pub id: u32, pub title: String, pub priority: Priority, pub done: bool }
#     impl Task {
#         pub fn new(id: u32, title: String, priority: Priority) -> Self {
#             Self { id, title, priority, done: false }
#         }
#     }
#     impl std::fmt::Display for Task {
#         fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}", self.title) }
#     }
# }
# mod storage {
#     use crate::task::Task;
#     pub fn load_tasks() -> Result<Vec<Task>, Box<dyn std::error::Error>> { Ok(Vec::new()) }
#     pub fn save_tasks(_: &[Task]) -> Result<(), Box<dyn std::error::Error>> { Ok(()) }
# }
# fn main() {}
```

> **Key Rust patterns used**: `iter().map().max()`, `iter().filter().collect()`, `iter_mut().find()`, `retain()`, `iter().filter().count()`. These replace Python's list comprehensions, `next(x for x in ...)`, and `sum(1 for x in ...)`.

**Checkpoint**: add `mod actions;` to `main.rs` and run `cargo build`.

***

## Step 5: Wire It Together (Ch. 8, 11)

Replace everything in `main.rs` with this:

```rust,ignore
// src/main.rs
mod task;
mod storage;
mod command;
mod actions;

use command::Command;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();  // like sys.argv[1:]
    let command = match Command::parse(&args) {
        Ok(cmd) => cmd,
        Err(e) => {
            eprintln!("Error: {e}");   // prints to stderr
            std::process::exit(1);     // like sys.exit(1)
        }
    };

    let result = match command {
        Command::Add { title, priority } => actions::add_task(title, priority),
        Command::List { show_done } => actions::list_tasks(show_done),
        Command::Done { id } => actions::complete_task(id),
        Command::Remove { id } => actions::remove_task(id),
        Command::Stats => actions::show_stats(),
        Command::Help => {
            print_help();
            Ok(())
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

fn print_help() {
    println!("rustdo — a task manager for Pythonistas learning Rust\n");
    println!("USAGE:");
    println!("  rustdo add <title> [low|medium|high]   Add a task");
    println!("  rustdo list [--all]                    List pending tasks");
    println!("  rustdo done <id>                       Mark task complete");
    println!("  rustdo remove <id>                     Remove a task");
    println!("  rustdo stats                           Show statistics");
    println!("  rustdo help                            Show this message");
}
```

Now run it. Everything after `--` goes to your program, not to Cargo:

```bash
$ cargo run -- add "Write Rust" high
Added: ⬜ 1 [🔴] Write Rust (2026-12-29T20:36:55)
$ cargo run -- add "Buy milk"
Added: ⬜ 2 [🟡] Buy milk (2026-12-29T20:36:55)
$ cargo run -- done 1
Completed: ✅ 1 [🔴] Write Rust (2026-12-29T20:36:55)
$ cargo run -- list
  ⬜ 2 [🟡] Buy milk (2026-12-29T20:36:55)

1 task(s) shown
```

Titles with spaces need quotes. Without them, the shell sends two words, and `milk` lands in the
place of the priority:

```bash
$ cargo run -- add Buy milk
Error: unknown priority: 'milk' (use low/medium/high)
```

Want to type `rustdo` instead of `cargo run --`? `cargo install --path .` puts the program on your PATH,
like `uv tool install .` does for a Python tool.

How the files depend on each other:

```mermaid
graph TD
    CLI["main.rs<br/>(CLI entry)"] --> CMD["command.rs<br/>(parse args)"]
    CLI --> ACT["actions.rs<br/>(business logic)"]
    CMD --> TASK["task.rs<br/>(data model)"]
    ACT --> STORE["storage.rs<br/>(JSON persistence)"]
    ACT --> TASK
    STORE --> TASK
    style CLI fill:#d4edda
    style CMD fill:#fff3cd
    style ACT fill:#fff3cd
    style STORE fill:#ffeeba
    style TASK fill:#ffeeba
```

***

## Step 6: Tests (Ch. 16)

```rust
// src/task.rs — add at the bottom
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_priority() {
        assert_eq!("high".parse::<Priority>().unwrap(), Priority::High);
        assert_eq!("H".parse::<Priority>().unwrap(), Priority::High);
        assert_eq!("med".parse::<Priority>().unwrap(), Priority::Medium);
        assert!("invalid".parse::<Priority>().is_err());
    }

    #[test]
    fn task_display() {
        let task = Task::new(1, "Write Rust".to_string(), Priority::High);
        let display = format!("{task}");
        assert!(display.contains("Write Rust"));
        assert!(display.contains("🔴"));
        assert!(display.contains("⬜")); // Not done yet
    }

    #[test]
    fn task_serialization_roundtrip() {
        let task = Task::new(1, "Test".to_string(), Priority::Low);
        let json = serde_json::to_string(&task).unwrap();
        let recovered: Task = serde_json::from_str(&json).unwrap();
        assert_eq!(recovered.title, "Test");
        assert_eq!(recovered.priority, Priority::Low);
    }
}
```

> **Python equivalent**: `pytest` tests. Run with `cargo test` instead of `pytest`. No test discovery magic needed — `#[test]` marks test functions explicitly.

***

## Stretch Goals

Once you have the basic version working, try these enhancements:

1. **Add `clap` for argument parsing** — Replace the hand-rolled parser with `clap`'s derive macros:
   ```bash
   cargo add clap --features derive
   ```
   ```rust,ignore
   use clap::Parser;
   use crate::task::Priority;

   #[derive(Parser)]
   enum Command {
       Add { title: String, #[arg(default_value = "medium")] priority: Priority },
       List { #[arg(long)] all: bool },
       Done { id: u32 },
       Remove { id: u32 },
       Stats,
   }

   fn main() {
       let command = Command::parse();   // Prints help and exits by itself on bad input
       // ... then the same match as before, without Help (clap prints it)
   }
   ```

2. **Add colored output** — Use the `colored` crate for terminal colors (like Python's `colorama`).

3. **Add due dates** — Add an `Option<NaiveDate>` field and filter overdue tasks.

4. **Add tags/categories** — Use `Vec<String>` for tags and filter with `.iter().any()`.

5. **Make it a library + binary** — Split into `lib.rs` + `main.rs` so the logic is reusable (Ch. 11 module pattern).

***

## What You Practiced

| Chapter | Concept | Where It Appeared |
|---------|---------|-------------------|
| Ch. 2 | Cargo | `cargo new`, `cargo add`, `cargo run -- ...` |
| Ch. 3, 4 | Types and strings | `u32`, `bool`, `String` vs `&str`, `format!` |
| Ch. 6 | Ownership + borrowing | `&[Task]` vs `Vec<Task>`, `iter_mut()` for completion |
| Ch. 7 | Structs + methods | `Task`, `Task::new()` |
| Ch. 8 | Enums + match | `Priority`, `Command`, exhaustive matching |
| Ch. 9 | Collections | `Vec<Task>`, `retain()`, `push()` |
| Ch. 10 | Error handling | `Result<T, E>`, `?` operator, `.ok_or()` |
| Ch. 11 | Crates + modules | `serde`, `mod task;`, `use crate::task::Task` |
| Ch. 12 | Traits | `Display`, `Serialize`, `Deserialize` |
| Ch. 13 | Type conversions | `FromStr` for Priority, `.into()` for error conversion |
| Ch. 14 | Closures + iterators | `filter`, `map`, `find`, `count`, `collect` |
| Ch. 16 | Testing | `#[test]`, `#[cfg(test)]`, assertion macros |

> 🎓 **Congratulations!** If you've built this project, you've used most of the core Rust in this book in one real program. Generics, lifetimes and concurrency are waiting for your next one. You're no longer only a Python developer learning Rust: you've built and tested a Rust tool of your own.

***

## Practice

Do these now, while the chapter is fresh. Click one if you opened the book with `tools/play.py`, or check yourself with `./ex ch22` in the `exercises` folder ([how it works](ch00-introduction.md#how-to-use-this-book)).

| Exercise | What you practise | Level |
|----------|-------------------|-------|
| `capstone 1` | Data model: enum, struct, `Display` | gentle |
| `capstone 2` | Parsing a line, with a custom error | medium |
| `capstone 3` | Summaries: iterators and `HashMap` | easy |
| `capstone 4` | JSON with serde | easy |
| `capstone 5` | `run_command`: everything together (do 01, 02 and 04 first: 05 contains their answers) | medium |
