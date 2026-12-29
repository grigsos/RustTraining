//! Exercise 02: a context manager becomes `Drop`.
//!
//! Goal: make "exit" happen by itself. When a value goes out of scope, Rust
//! calls its `drop` method, also on an early `return`. No `with` block needed.
//!
//! Python original:
//!
//! ```text
//! class Section:
//!     def __init__(self, log, name):
//!         self.log = log
//!         self.name = name
//!
//!     def __enter__(self):
//!         self.log.append(f"enter {self.name}")
//!         return self
//!
//!     def write(self, message):
//!         self.log.append(f"{self.name}: {message}")
//!
//!     def __exit__(self, *exc):
//!         self.log.append(f"exit {self.name}")
//!
//! def run_job(log, steps):
//!     with Section(log, "job") as job:
//!         for step in steps:
//!             if step == "boom":
//!                 raise ValueError("job failed")
//!             job.write(step)
//! ```
//!
//! `<'a>` on the struct says: a `Section` cannot outlive the log it borrows.
//!
//! Run: `cargo test --offline -p python-patterns --test ex02`

pub struct Section<'a> {
    pub log: &'a mut Vec<String>,
    pub name: String,
}

impl<'a> Section<'a> {
    /// Log "enter NAME" and return the guard. This is `__enter__`.
    pub fn enter(log: &'a mut Vec<String>, name: &str) -> Self {
        todo!()
    }

    /// Log "NAME: MESSAGE".
    pub fn write(&mut self, message: &str) {
        todo!()
    }
}

impl Drop for Section<'_> {
    /// Log "exit NAME". This is `__exit__`.
    fn drop(&mut self) {
        // TODO: write the body. (You never call `drop` yourself.)
    }
}

/// Inside a section called "job", write each step. At the step "boom", stop
/// and return `Err("job failed".to_string())`. "exit job" must be logged
/// in both cases.
pub fn run_job(log: &mut Vec<String>, steps: &[&str]) -> Result<(), String> {
    todo!()
}
