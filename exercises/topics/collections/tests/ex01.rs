use collections::ex01::*;

#[test]
fn splits_a_long_time() {
    assert_eq!(split_seconds(3725), (1, 2, 5), "1 h, 2 min, 5 s");
}

#[test]
fn splits_under_a_minute() {
    assert_eq!(split_seconds(59), (0, 0, 59), "no hours or minutes");
}

#[test]
fn finds_midpoint() {
    assert_eq!(
        midpoint((0.0, 0.0), (4.0, 10.0)),
        (2.0, 5.0),
        "average x and y separately"
    );
}

#[test]
fn describes_a_person() {
    assert_eq!(describe(("Ada", 36)), "Ada is 36", "name, then age");
}
