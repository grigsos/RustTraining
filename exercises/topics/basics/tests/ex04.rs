use basics::ex04::*;

#[test]
fn recognises_even_numbers() {
    assert!(is_even(4), "4 is even");
    assert!(is_even(0), "0 is even");
    assert!(!is_even(-3), "-3 is odd");
}

#[test]
fn picks_the_larger_number() {
    assert_eq!(larger(3, 9), 9, "9 is larger than 3");
    assert_eq!(larger(-2, -8), -2, "-2 is larger than -8");
    assert_eq!(larger(5, 5), 5, "equal numbers give that number");
}

#[test]
fn children_are_free() {
    assert_eq!(ticket_price(4, false), 0, "under 6 is free");
    assert_eq!(ticket_price(5, true), 0, "free wins over the student price");
}

#[test]
fn reduced_and_full_prices() {
    assert_eq!(ticket_price(6, false), 10, "6 is no longer free");
    assert_eq!(ticket_price(20, true), 7, "students pay 7");
    assert_eq!(ticket_price(65, false), 7, "65 counts as senior");
    assert_eq!(ticket_price(64, false), 10, "64 pays full price");
}

#[test]
fn knows_leap_years() {
    assert!(is_leap_year(2028), "2028 divides by 4");
    assert!(!is_leap_year(2027), "2027 does not divide by 4");
    assert!(!is_leap_year(1900), "centuries are not leap years");
    assert!(is_leap_year(2000), "except every 400th year");
}
