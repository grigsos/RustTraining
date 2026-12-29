use closures_and_iterators::ex03::*;

#[test]
fn adds_up_lengths() {
    assert_eq!(total_length(&["ab", "", "cde"]), 5, "2 + 0 + 3");
    assert_eq!(total_length(&[]), 0, "an empty sum is 0");
}

#[test]
fn spots_a_negative_number() {
    assert!(has_negative(&[3, -1, 4]), "-1 is below zero");
    assert!(!has_negative(&[0, 2]), "zero is not negative");
}

#[test]
fn checks_every_character() {
    assert!(all_digits("2026"), "only digits");
    assert!(!all_digits("20x6"), "x is not a digit");
    assert!(all_digits(""), "`all` of nothing is true");
}

#[test]
fn folds_digits_into_a_number() {
    assert_eq!(digits_to_number(&[4, 0, 7]), 407, "order matters");
    assert_eq!(digits_to_number(&[]), 0, "fold returns the starting value");
}
