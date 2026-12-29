use control_flow::ex04::*;

#[test]
fn february() {
    assert_eq!(days_in_month(2, false), 28, "normal February");
    assert_eq!(days_in_month(2, true), 29, "leap February");
}

#[test]
fn long_and_short_months() {
    for month in [4, 6, 9, 11] {
        assert_eq!(days_in_month(month, false), 30, "month {month}");
    }
    for month in [1, 3, 5, 7, 8, 10, 12] {
        assert_eq!(days_in_month(month, false), 31, "month {month}");
    }
}

#[test]
fn not_a_month() {
    assert_eq!(days_in_month(0, false), 0, "there is no month 0");
    assert_eq!(days_in_month(13, true), 0, "there is no month 13");
}

#[test]
fn origin_and_axes() {
    assert_eq!(where_is(0, 0), "origin", "(0, 0) beats both axis rules");
    assert_eq!(where_is(-3, 0), "x-axis", "y is 0");
    assert_eq!(where_is(0, 7), "y-axis", "x is 0");
}

#[test]
fn off_the_axes() {
    assert_eq!(where_is(2, 3), "first quadrant", "both positive");
    assert_eq!(where_is(-2, 3), "elsewhere", "x is negative");
    assert_eq!(where_is(2, -3), "elsewhere", "y is negative");
}
