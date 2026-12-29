use types_and_strings::ex01::*;

#[test]
fn average_keeps_the_fraction() {
    assert_eq!(
        average(7, 2),
        3.5,
        "7 / 2 should be 3.5: convert to f64 before dividing"
    );
}

#[test]
fn average_of_an_exact_division() {
    assert_eq!(average(90, 3), 30.0, "90 points over 3 games is 30.0");
}

#[test]
fn cents_are_rounded_not_cut() {
    assert_eq!(
        to_cents(19.99),
        1999,
        "19.99 * 100.0 is just below 1999: round before casting"
    );
}

#[test]
fn whole_dollars() {
    assert_eq!(to_cents(5.0), 500, "5 dollars is 500 cents");
}

#[test]
fn low_byte_drops_the_high_bits() {
    assert_eq!(low_byte(65), 65, "65 already fits in a u8");
    assert_eq!(low_byte(300), 44, "300 % 256 is 44");
}
