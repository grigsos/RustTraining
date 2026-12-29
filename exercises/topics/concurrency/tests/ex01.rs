use concurrency::ex01::*;

#[test]
fn finds_total_and_max() {
    assert_eq!(
        total_and_max(&[3, 9, 4]),
        (16, 9),
        "3+9+4 = 16, largest is 9"
    );
}

#[test]
fn empty_list_gives_zeros() {
    assert_eq!(total_and_max(&[]), (0, 0), "no numbers: sum 0, max 0");
}

#[test]
fn sums_both_halves() {
    let numbers: Vec<u32> = (1..=100).collect();
    assert_eq!(sum_in_halves(&numbers), 5050, "1 to 100 adds up to 5050");
}

#[test]
fn odd_length_loses_nothing() {
    assert_eq!(
        sum_in_halves(&[1, 2, 3, 4, 5]),
        15,
        "every number counts once"
    );
    assert_eq!(sum_in_halves(&[7]), 7, "one number: the left half is empty");
}
