use error_handling::ex03::*;

fn err(message: &str) -> Result<u32, String> {
    Err(message.to_string())
}

#[test]
fn parses_times() {
    assert_eq!(minutes_since_midnight("09:30"), Ok(570), "9 * 60 + 30");
    assert_eq!(minutes_since_midnight("23:59"), Ok(1439), "last minute");
}

#[test]
fn needs_a_colon() {
    assert_eq!(
        minutes_since_midnight("0930"),
        err("missing ':'"),
        "no colon"
    );
}

#[test]
fn names_the_bad_part() {
    assert_eq!(minutes_since_midnight("ab:10"), err("bad hour: ab"), "hour");
    assert_eq!(minutes_since_midnight("10:"), err("bad minute: "), "empty");
}

#[test]
fn checks_the_range() {
    assert_eq!(minutes_since_midnight("24:00"), err("out of range"), "hour");
    assert_eq!(
        minutes_since_midnight("12:60"),
        err("out of range"),
        "minute"
    );
}

#[test]
fn measures_a_duration() {
    assert_eq!(duration("09:30", "11:00"), Ok(90), "an hour and a half");
}

#[test]
fn duration_passes_errors_on() {
    assert_eq!(duration("9h", "11:00"), err("missing ':'"), "bad start");
    assert_eq!(
        duration("11:00", "09:00"),
        err("ends before it starts"),
        "check the order before subtracting"
    );
}
