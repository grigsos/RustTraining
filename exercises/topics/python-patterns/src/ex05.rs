//! Exercise 05: JSON with serde.
//!
//! Goal: turn JSON text into typed structs and back. `Deserialize` reads,
//! `Serialize` writes. `#[serde(...)]` lines above a FIELD adjust the mapping:
//! add the ones `Task` needs (part of the exercise).
//!
//! Python original:
//!
//! ```text
//! import json
//! from dataclasses import asdict, dataclass
//!
//! @dataclass
//! class Task:
//!     title: str
//!     kind: str            # the JSON key is "type"
//!     priority: int = 3
//!     done: bool = False
//!
//! def parse_tasks(text):
//!     tasks = []
//!     for raw in json.loads(text):
//!         raw["kind"] = raw.pop("type")
//!         tasks.append(Task(**raw))
//!     return tasks
//!
//! def open_titles(text):
//!     return [t.title for t in parse_tasks(text) if not t.done]
//!
//! def complete(text, title):
//!     tasks = parse_tasks(text)
//!     for t in tasks:
//!         if t.title == title:
//!             t.done = True
//!     rows = [asdict(t) for t in tasks]
//!     for row in rows:
//!         row["type"] = row.pop("kind")
//!     return json.dumps(rows)
//! ```
//!
//! Run: `cargo test --offline -p python-patterns --test ex05`

use serde::{Deserialize, Serialize};

/// In JSON, "type" and "title" are required. A missing "priority" means 3 and
/// a missing "done" means false. (`type` is a keyword, so the field is `kind`.)
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub title: String,
    pub kind: String,
    pub priority: u8,
    pub done: bool,
}

/// Read a JSON array of tasks.
pub fn parse_tasks(text: &str) -> Result<Vec<Task>, serde_json::Error> {
    todo!()
}

/// Titles of the tasks that are not done, in the original order.
pub fn open_titles(text: &str) -> Result<Vec<String>, serde_json::Error> {
    todo!()
}

/// Mark every task with this title as done and return the new JSON.
pub fn complete(text: &str, title: &str) -> Result<String, serde_json::Error> {
    todo!()
}
