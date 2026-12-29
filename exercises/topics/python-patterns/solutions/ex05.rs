//! Solution 05: JSON with serde.

use serde::{Deserialize, Serialize};

/// One task, as stored in JSON.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub title: String,
    // Used in both directions: reading and writing.
    #[serde(rename = "type")]
    pub kind: String,
    // When the key is missing, call this function for the value.
    #[serde(default = "default_priority")]
    pub priority: u8,
    // Plain `default` uses the type's default, which is `false` for `bool`.
    #[serde(default)]
    pub done: bool,
}

fn default_priority() -> u8 {
    3
}

/// Read a JSON array of tasks.
pub fn parse_tasks(text: &str) -> Result<Vec<Task>, serde_json::Error> {
    // The return type tells `from_str` what to build. Bad input is an `Err`.
    serde_json::from_str(text)
}

/// Titles of unfinished tasks.
pub fn open_titles(text: &str) -> Result<Vec<String>, serde_json::Error> {
    let titles = parse_tasks(text)?
        .into_iter()
        .filter(|t| !t.done)
        .map(|t| t.title) // move the `String` out; no clone needed
        .collect();
    Ok(titles)
}

/// Mark tasks as done and write the JSON again.
pub fn complete(text: &str, title: &str) -> Result<String, serde_json::Error> {
    let mut tasks = parse_tasks(text)?;
    for task in &mut tasks {
        if task.title == title {
            task.done = true;
        }
    }
    serde_json::to_string(&tasks)
}
