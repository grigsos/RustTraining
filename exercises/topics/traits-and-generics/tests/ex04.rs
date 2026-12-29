use traits_and_generics::ex04::*;

#[test]
fn largest_of_numbers() {
    assert_eq!(largest(&[3, 9, 2]), Some(9), "integers");
    assert_eq!(largest(&[-5, -2, -8]), Some(-2), "do not start from 0");
}

#[test]
fn largest_of_other_types() {
    assert_eq!(largest(&[1.5, 0.5]), Some(1.5), "floats work too");
    assert_eq!(largest(&['a', 'z', 'm']), Some('z'), "so do chars");
}

#[test]
fn largest_of_nothing() {
    let empty: [i32; 0] = [];
    assert_eq!(largest(&empty), None, "no items, no largest");
}

#[test]
fn counting() {
    assert_eq!(count_of(&[1, 2, 1, 1], &1), 3, "three ones");
    assert_eq!(count_of(&["a", "b"], &"c"), 0, "nothing matches");
}

#[test]
fn brackets() {
    assert_eq!(bracketed(&[1, 2]), "[1][2]", "no separator");
    assert_eq!(bracketed(&["hi"]), "[hi]", "strings work too");
    assert_eq!(bracketed::<u8>(&[]), "", "empty slice, empty string");
}
