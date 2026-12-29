use unsafe_and_testing::ex05::*;

#[test]
fn first_and_last_of_several() {
    assert_eq!(first_and_last(&[3, 1, 4]), Some((3, 4)), "both ends");
}

#[test]
fn one_element_is_both_ends() {
    assert_eq!(first_and_last(&[7]), Some((7, 7)), "same element twice");
}

#[test]
fn empty_slice_has_no_ends() {
    assert_eq!(first_and_last(&[]), None, "check before the unsafe block");
}

#[test]
fn index_inside() {
    assert_eq!(get_or(&[10, 20, 30], 0, -1), 10, "first");
    assert_eq!(get_or(&[10, 20, 30], 2, -1), 30, "last");
}

#[test]
fn index_outside() {
    assert_eq!(get_or(&[10, 20, 30], 3, -1), -1, "one past the end");
    assert_eq!(get_or(&[], 0, 5), 5, "empty slice");
    assert_eq!(get_or(&[10], usize::MAX, 5), 5, "very far away");
}
