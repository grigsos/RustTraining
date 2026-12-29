use python_patterns::ex02::*;

#[test]
fn enter_and_exit() {
    let mut log = Vec::new();
    {
        let _guard = Section::enter(&mut log, "db");
    } // `_guard` is dropped here
    assert_eq!(log, ["enter db", "exit db"], "drop must log the exit");
}

#[test]
fn write_uses_the_name() {
    let mut log = Vec::new();
    let mut section = Section::enter(&mut log, "io");
    section.write("open");
    drop(section); // `drop(value)` ends its life early
    assert_eq!(log, ["enter io", "io: open", "exit io"]);
}

#[test]
fn job_succeeds() {
    let mut log = Vec::new();
    let result = run_job(&mut log, &["load", "save"]);
    assert_eq!(result, Ok(()));
    assert_eq!(log, ["enter job", "job: load", "job: save", "exit job"]);
}

#[test]
fn job_fails_but_still_exits() {
    let mut log = Vec::new();
    let result = run_job(&mut log, &["load", "boom", "save"]);
    assert_eq!(result, Err("job failed".to_string()));
    assert_eq!(
        log,
        ["enter job", "job: load", "exit job"],
        "nothing after boom, but the exit is still logged"
    );
}
