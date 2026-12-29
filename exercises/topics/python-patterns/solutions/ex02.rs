//! Solution 02: a context manager as a guard with `Drop`.

pub struct Section<'a> {
    pub log: &'a mut Vec<String>,
    pub name: String,
}

impl<'a> Section<'a> {
    /// Log "enter NAME" and return the guard.
    pub fn enter(log: &'a mut Vec<String>, name: &str) -> Self {
        log.push(format!("enter {name}"));
        Section {
            log,
            name: name.to_string(),
        }
    }

    /// Log "NAME: MESSAGE".
    pub fn write(&mut self, message: &str) {
        // The guard holds the only borrow of the log, so write through it.
        self.log.push(format!("{}: {message}", self.name));
    }
}

impl Drop for Section<'_> {
    fn drop(&mut self) {
        self.log.push(format!("exit {}", self.name));
    }
}

/// Run the steps inside a "job" section.
pub fn run_job(log: &mut Vec<String>, steps: &[&str]) -> Result<(), String> {
    let mut job = Section::enter(log, "job");
    for &step in steps {
        if step == "boom" {
            // Leaving early still drops `job`, so "exit job" is logged.
            return Err("job failed".to_string());
        }
        job.write(step);
    }
    Ok(())
}
