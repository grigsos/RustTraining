use python_patterns::ex05::*;

// `r#"..."#` is a raw string: quotes inside need no backslashes.
const TASKS: &str = r#"[
    {"title": "pack", "type": "home", "priority": 1, "done": true},
    {"title": "fly", "type": "travel"}
]"#;

#[test]
fn reads_renamed_key_and_defaults() {
    let tasks = parse_tasks(TASKS).expect("check the #[serde(...)] lines on Task");
    let expected = Task {
        title: "fly".to_string(),
        kind: "travel".to_string(),
        priority: 3,
        done: false,
    };
    assert_eq!(tasks.len(), 2);
    assert_eq!(tasks[1], expected, "priority 3 and done false by default");
}

#[test]
fn bad_input_is_an_error() {
    assert!(parse_tasks("not json").is_err());
    assert!(
        parse_tasks(r#"[{"type": "home"}]"#).is_err(),
        "a task without a title is invalid"
    );
}

#[test]
fn lists_open_titles() {
    let titles = open_titles(TASKS).expect("valid JSON");
    assert_eq!(titles, ["fly"], "\"pack\" is already done");
}

#[test]
fn completing_writes_json() {
    let text = complete(TASKS, "fly").expect("valid JSON");
    let value: serde_json::Value = serde_json::from_str(&text).expect("output is JSON");
    assert_eq!(value[1]["done"], true);
    assert_eq!(value[1]["type"], "travel", "write the key as \"type\"");
    assert_eq!(value[0]["priority"], 1, "other tasks are kept");
}
