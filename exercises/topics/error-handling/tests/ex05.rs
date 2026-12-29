use error_handling::ex05::*;

#[test]
fn prices_a_line() {
    assert_eq!(line_cost("apple:3"), Ok(90), "3 * 30");
    assert_eq!(line_cost("bread:1"), Ok(250), "1 * 250");
}

#[test]
fn totals_an_order() {
    assert_eq!(order_total(&["apple:2", "milk:1"]), Ok(180), "60 + 120");
    assert_eq!(order_total(&[]), Ok(0), "an empty order costs nothing");
}

#[test]
fn returns_the_right_variant() {
    assert_eq!(
        line_cost("apple"),
        Err(OrderError::MissingColon("apple".to_string())),
        "no colon: keep the whole line"
    );
    assert_eq!(
        order_total(&["apple:1", "kiwi:2"]),
        Err(OrderError::UnknownItem("kiwi".to_string())),
        "the first bad line stops the order"
    );
    assert_eq!(line_cost("milk:0"), Err(OrderError::ZeroQuantity), "zero");
}

#[test]
fn writes_messages() {
    let message = |line| line_cost(line).unwrap_err().to_string();
    assert_eq!(message("apple"), "no ':' in 'apple'", "MissingColon text");
    assert_eq!(message("kiwi:2"), "unknown item: kiwi", "UnknownItem text");
    assert_eq!(message("milk:0"), "quantity is zero", "ZeroQuantity text");
}

#[test]
fn wraps_the_parse_error() {
    let error = line_cost("milk:lots").unwrap_err();
    assert!(
        matches!(error, OrderError::BadQuantity(_)),
        "expected BadQuantity, got {error:?}"
    );
    assert_eq!(
        error.to_string(),
        "bad quantity: invalid digit found in string",
        "include the parse error with {{0}}"
    );
}
