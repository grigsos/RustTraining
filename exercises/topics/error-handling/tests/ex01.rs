use error_handling::ex01::*;

#[test]
fn divides() {
    assert_eq!(divide(7, 2), Ok(3), "integer division drops the remainder");
}

#[test]
fn zero_divisor_is_an_error() {
    assert_eq!(
        divide(1, 0),
        Err("cannot divide by zero".to_string()),
        "b == 0 must give Err, not a panic"
    );
}

#[test]
fn describes_success() {
    assert_eq!(describe(9, 3), "9 / 3 = 3", "check the spacing");
}

#[test]
fn describes_failure() {
    assert_eq!(
        describe(5, 0),
        "error: cannot divide by zero",
        "put \"error: \" in front of the message"
    );
}
