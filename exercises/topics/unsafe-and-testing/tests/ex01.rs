use unsafe_and_testing::ex01::*;

#[test]
fn even_split() {
    assert_eq!(split_bill(900, 3), Ok(vec![300, 300, 300]), "900 over 3");
}

#[test]
fn leftover_cents_go_to_the_first_people() {
    assert_eq!(
        split_bill(1000, 3),
        Ok(vec![334, 333, 333]),
        "no cent may get lost"
    );
}

#[test]
fn more_people_than_cents() {
    assert_eq!(split_bill(2, 4), Ok(vec![1, 1, 0, 0]), "2 cents over 4");
}

#[test]
fn nobody_at_the_table() {
    assert_eq!(
        split_bill(100, 0),
        Err(BillError::NoPeople),
        "zero people is an error, not a panic"
    );
}

#[test]
fn formatting() {
    assert_eq!(format_cents(1234), "12.34", "ordinary amount");
    assert_eq!(format_cents(5), "0.05", "pad the cents with a zero");
    assert_eq!(format_cents(700), "7.00", "whole amounts keep two digits");
}
