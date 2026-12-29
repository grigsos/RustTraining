use basics::ex03::*;

#[test]
fn counts_full_boxes() {
    assert_eq!(full_boxes(20), 3, "20 eggs fill 3 boxes of 6");
    assert_eq!(full_boxes(5), 0, "5 eggs do not fill any box");
}

#[test]
fn counts_loose_eggs() {
    assert_eq!(loose_eggs(20), 2, "3 boxes hold 18, so 2 eggs are left");
    assert_eq!(loose_eggs(12), 0, "12 eggs fit exactly");
}

#[test]
fn average_keeps_the_decimals() {
    let got = average(1, 2, 2);
    assert!(
        (got - 5.0 / 3.0).abs() < 1e-9,
        "average(1, 2, 2) should be about 1.667, got {got}. Convert to f64 before dividing"
    );
}

#[test]
fn average_of_negative_numbers() {
    let got = average(-3, -4, -4);
    assert!(
        (got + 11.0 / 3.0).abs() < 1e-9,
        "average(-3, -4, -4) should be about -3.667, got {got}"
    );
}

#[test]
fn formats_a_clock() {
    assert_eq!(clock(125), "02:05", "125 s is 2 min 5 s, padded with zeros");
    assert_eq!(clock(0), "00:00", "zero should still show four digits");
    assert_eq!(clock(3599), "59:59", "the largest value under an hour");
}
