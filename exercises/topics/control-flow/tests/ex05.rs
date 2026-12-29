use control_flow::ex05::*;

#[test]
fn finds_smallest_first_factor() {
    assert_eq!(factor_pair(12, 10), (2, 6), "(2, 6) comes before (3, 4)");
}

#[test]
fn finds_a_square() {
    assert_eq!(factor_pair(49, 10), (7, 7), "a and b may be equal");
}

#[test]
fn no_factor_pair() {
    assert_eq!(factor_pair(13, 20), (0, 0), "13 is prime");
    assert_eq!(factor_pair(100, 9), (0, 0), "10 * 10 is over the limit");
}

#[test]
fn triangle_start() {
    assert_eq!(first_sum_above(0), (1, 1), "the very first number passes 0");
}

#[test]
fn triangle_further() {
    // Totals: 1 | 2 4 | 5 7 10
    assert_eq!(first_sum_above(4), (3, 1), "4 is not greater than 4");
    assert_eq!(first_sum_above(7), (3, 3), "the total reaches 10 here");
}
