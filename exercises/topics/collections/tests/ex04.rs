use collections::ex04::*;

#[test]
fn builds_squares() {
    assert_eq!(squares(4), vec![1, 4, 9, 16], "1 to 4 inclusive");
    assert_eq!(squares(0), Vec::<u32>::new(), "nothing to square");
}

#[test]
fn sorts_a_copy() {
    let original = vec![3, 1, 2];
    assert_eq!(sorted_copy(&original), vec![1, 2, 3], "smallest first");
    assert_eq!(original, vec![3, 1, 2], "the input is unchanged");
}

#[test]
fn removes_duplicates_in_order() {
    assert_eq!(
        unique(&[3, 1, 3, 2, 1]),
        vec![3, 1, 2],
        "keep the order of first appearance"
    );
}

#[test]
fn appends_to_the_end() {
    let mut target = vec![1];
    add_all(&mut target, &[2, 3]);
    assert_eq!(target, vec![1, 2, 3], "target itself grows");
}
