use conversions::ex04::*;

#[test]
fn known_months() {
    assert_eq!(Month::try_from(1), Ok(Month::January), "1 is January");
    assert_eq!(Month::try_from(2), Ok(Month::February), "2 is February");
    assert_eq!(Month::try_from(3), Ok(Month::March), "3 is March");
}

#[test]
fn unknown_months_return_the_number() {
    assert_eq!(Month::try_from(0), Err(0), "there is no month 0");
    assert_eq!(Month::try_from(9), Err(9), "give the bad number back");
}

#[test]
fn percent_in_range() {
    assert_eq!(Percent::try_from(0), Ok(Percent(0)), "0 is allowed");
    let full: Result<Percent, RangeError> = 100_i64.try_into();
    assert_eq!(full, Ok(Percent(100)), "100 is allowed");
}

#[test]
fn percent_out_of_range() {
    assert_eq!(Percent::try_from(-1), Err(RangeError::Negative), "below 0");
    assert_eq!(Percent::try_from(101), Err(RangeError::TooBig), "over 100");
    assert_eq!(
        Percent::try_from(256),
        Err(RangeError::TooBig),
        "256 as u8 would wrap round to 0"
    );
}
