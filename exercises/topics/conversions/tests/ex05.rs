use conversions::ex05::*;

#[test]
fn parses_a_good_line() {
    let expected = Order {
        item: String::from("apple"),
        quantity: 3,
    };
    assert_eq!("apple:3".parse(), Ok(expected), "item:quantity");
}

#[test]
fn reports_a_missing_colon_or_item() {
    let no_colon = "apple 3".parse::<Order>();
    assert_eq!(no_colon, Err(OrderError::MissingColon), "there is no ':'");
    let no_item = ":3".parse::<Order>();
    assert_eq!(no_item, Err(OrderError::EmptyItem), "nothing before ':'");
}

#[test]
fn reports_a_bad_quantity() {
    let result = "apple:lots".parse::<Order>();
    assert!(
        matches!(result, Err(OrderError::BadQuantity(_))),
        "expected BadQuantity, got {result:?}"
    );
}

#[test]
fn totals_all_lines() {
    let lines = ["apple:3", "pear:4"];
    assert_eq!(total_quantity(&lines), Ok(7), "3 + 4");
    assert_eq!(total_quantity(&[]), Ok(0), "no lines");
}

#[test]
fn total_stops_at_a_bad_line() {
    let lines = ["apple:3", "pear", "fig:x"];
    assert_eq!(
        total_quantity(&lines),
        Err(OrderError::MissingColon),
        "return the FIRST error"
    );
}
