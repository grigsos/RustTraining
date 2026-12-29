use idioms::ex04::*;

#[test]
fn reads_a_good_line() {
    assert_eq!(
        parse_entry(" ada : 90 "),
        Ok(("ada", 90)),
        "trim both parts"
    );
}

#[test]
fn missing_colon_is_an_error() {
    let expected = Err(EntryError::MissingColon("ada 90".to_string()));
    assert_eq!(parse_entry("ada 90"), expected, "no ':' must not panic");
}

#[test]
fn bad_score_is_an_error() {
    let expected = Err(EntryError::BadScore("ninety".to_string()));
    assert_eq!(parse_entry("ada: ninety"), expected, "not a number");
}

#[test]
fn totals_and_skips_blank_lines() {
    assert_eq!(total_score("ada:90\n\n  \nalan:80\n"), Ok(170), "90 + 80");
    assert_eq!(total_score(""), Ok(0), "no lines, total 0");
}

#[test]
fn first_bad_line_wins() {
    let expected = Err(EntryError::BadScore("x".to_string()));
    assert_eq!(
        total_score("a:1\nb:x\nno colon"),
        expected,
        "stop at line 2"
    );
}
