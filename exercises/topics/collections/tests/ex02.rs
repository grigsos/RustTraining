use collections::ex02::*;

#[test]
fn adds_up() {
    assert_eq!(total(&[1, 2, 3, -4]), 2, "1 + 2 + 3 - 4");
    assert_eq!(total(&[]), 0, "nothing to add");
}

#[test]
fn takes_three() {
    assert_eq!(
        first_three(&[5, 6, 7, 8]),
        [5, 6, 7],
        "only the first three"
    );
}

#[test]
fn takes_what_there_is() {
    assert_eq!(first_three(&[5]), [5], "a short slice must not panic");
}

#[test]
fn slices_the_weekend() {
    let week = [10, 11, 12, 13, 14, 15, 16];
    assert_eq!(weekend(&week), [15, 16], "Saturday and Sunday");
}

#[test]
fn finds_warmest_day() {
    let week = [12, 15, 21, 18, 21, 9, 10];
    assert_eq!(warmest_day(&week), (2, 21), "the first 21 is at index 2");
}

#[test]
fn works_below_zero() {
    let week = [-9, -8, -7, -6, -5, -4, -3];
    assert_eq!(warmest_day(&week), (6, -3), "do not start from 0 degrees");
}
