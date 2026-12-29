use conversions::ex01::*;

#[test]
fn minutes_with_from() {
    assert_eq!(
        Seconds::from(Minutes(3)),
        Seconds(180),
        "3 minutes is 180 s"
    );
}

#[test]
fn hours_with_into() {
    let s: Seconds = Hours(2).into();
    assert_eq!(s, Seconds(7200), "2 hours is 7200 s");
}

#[test]
fn large_values_do_not_overflow() {
    assert_eq!(
        Seconds::from(Hours(u32::MAX)),
        Seconds(u64::from(u32::MAX) * 3600),
        "convert to u64 BEFORE multiplying"
    );
    assert_eq!(
        Seconds::from(Minutes(u32::MAX)),
        Seconds(u64::from(u32::MAX) * 60),
        "convert to u64 BEFORE multiplying"
    );
}

#[test]
fn bonus_is_added() {
    assert_eq!(add_bonus(5_000_000_000, 7), 5_000_000_007, "total + bonus");
}
