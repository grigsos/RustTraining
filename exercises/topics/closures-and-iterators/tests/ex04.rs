use closures_and_iterators::ex04::*;

#[test]
fn numbers_lines_from_one() {
    assert_eq!(
        numbered(&["eggs", "milk"]),
        vec!["1. eggs", "2. milk"],
        "counting starts at 1"
    );
}

#[test]
fn multiplies_pairs_and_adds_them() {
    assert_eq!(order_total(&[5, 2], &[3, 4]), 23, "5*3 + 2*4");
    assert_eq!(
        order_total(&[5, 2, 9], &[1]),
        5,
        "zip stops at the shorter list"
    );
}

#[test]
fn finds_all_positions() {
    let items = ["a", "b", "a"];
    assert_eq!(positions_of(&items, "a"), vec![0, 2], "both copies of a");
    assert!(positions_of(&items, "z").is_empty(), "z is not there");
}

#[test]
fn counts_rises_between_neighbours() {
    assert_eq!(count_rises(&[1, 3, 2, 2, 5]), 2, "1->3 and 2->5");
    assert_eq!(count_rises(&[]), 0, "no values, no rises");
}
