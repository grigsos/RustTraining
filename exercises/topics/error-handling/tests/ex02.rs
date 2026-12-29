use error_handling::ex02::*;

#[test]
fn adds_two_numbers() {
    assert_eq!(add_texts("40", "2"), Ok(42), "both texts are numbers");
}

#[test]
fn either_side_can_fail() {
    assert!(add_texts("x", "2").is_err(), "the first text is bad");
    assert!(add_texts("2", "y").is_err(), "the second text is bad");
}

#[test]
fn sums_a_slice() {
    assert_eq!(sum_all(&["1", "2", "-4"]), Ok(-1), "negatives are fine");
    assert_eq!(sum_all(&[]), Ok(0), "nothing to add gives 0");
}

#[test]
fn one_bad_item_fails_the_sum() {
    assert!(
        sum_all(&["1", "two", "3"]).is_err(),
        "do not skip bad items: return the error"
    );
}

#[test]
fn falls_back_to_zero() {
    assert_eq!(add_or_zero("5", "6"), 11, "good input is added");
    assert_eq!(add_or_zero("5", ""), 0, "bad input gives 0");
}
