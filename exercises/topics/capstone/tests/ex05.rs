use capstone::ex05::*;

/// Runs a command that must succeed.
fn run(list: &mut Vec<Expense>, line: &str) -> String {
    run_command(list, line).unwrap_or_else(|e| panic!("{line:?} failed: {e}"))
}

#[test]
fn add_then_list() {
    let mut list = Vec::new();
    assert_eq!(run(&mut list, "list"), "no expenses yet");
    assert_eq!(
        run(&mut list, "add 12.5 food lunch"),
        "added: 12.50 food: lunch"
    );
    run(&mut list, "add 30 travel night train");
    assert_eq!(
        run(&mut list, "  list  "),
        "1. 12.50 food: lunch\n2. 30.00 travel: night train"
    );
}

#[test]
fn total_and_summary() {
    let mut list = Vec::new();
    assert_eq!(run(&mut list, "total"), "total: 0.00");
    assert_eq!(run(&mut list, "summary"), "no expenses yet");
    for line in ["add 5 other pen", "add 4 food tea", "add 1 food bun"] {
        run(&mut list, line);
    }
    run(&mut list, "add 9 rent locker");
    assert_eq!(run(&mut list, "total"), "total: 19.00");
    assert_eq!(
        run(&mut list, "summary"),
        "rent: 9.00\nfood: 5.00\nother: 5.00",
        "biggest first, ties in category order"
    );
}

#[test]
fn remove_counts_from_one() {
    let mut list = Vec::new();
    run(&mut list, "add 1 food a");
    run(&mut list, "add 2 food b");
    for bad in ["0", "3", "x", ""] {
        let result = run_command(&mut list, &format!("remove {bad}"));
        assert!(
            matches!(result, Err(CommandError::NoSuchExpense(ref s)) if s == bad),
            "remove {bad:?} gave {result:?}"
        );
    }
    assert_eq!(run(&mut list, "remove 1"), "removed: 1.00 food: a");
    assert_eq!(list.len(), 1);
}

#[test]
fn save_and_load() {
    let mut list = Vec::new();
    run(&mut list, "add 2.50 travel bus to the airport");
    let json = run(&mut list, "save");
    let mut other = Vec::new();
    let reply = run(&mut other, &format!("load {json}"));
    assert_eq!(reply, "loaded 1 expense(s)");
    assert_eq!(other, list, "loading gives back the same list");
}

#[test]
fn failures_change_nothing() {
    let mut list = Vec::new();
    run(&mut list, "add 1 food a");
    let before = list.clone();
    assert!(matches!(
        run_command(&mut list, "add lots food b"),
        Err(CommandError::BadExpense)
    ));
    assert!(matches!(
        run_command(&mut list, "load oops"),
        Err(CommandError::Json(_))
    ));
    assert!(matches!(
        run_command(&mut list, "dance"),
        Err(CommandError::Unknown(ref c)) if c == "dance"
    ));
    assert_eq!(list, before);
}
