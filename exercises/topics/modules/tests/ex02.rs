use modules::ex02::*;

#[test]
fn child_price() {
    assert_eq!(cinema::price_cents(5), 600, "5 is a child");
    assert_eq!(cinema::price_cents(11), 600, "11 is still a child");
}

#[test]
fn adult_price() {
    assert_eq!(cinema::price_cents(12), 1000, "12 pays the adult price");
    assert_eq!(cinema::price_cents(64), 1000, "64 is not yet a senior");
}

#[test]
fn senior_price() {
    assert_eq!(cinema::price_cents(65), 800, "65 is a senior");
}

#[test]
fn small_group_pays_full() {
    assert_eq!(
        cinema::group_total_cents(&[30, 8, 70]),
        2400,
        "1000 + 600 + 800"
    );
    assert_eq!(cinema::group_total_cents(&[]), 0, "nobody pays nothing");
}

#[test]
fn group_of_four_gets_discount() {
    assert_eq!(
        cinema::group_total_cents(&[30, 30, 8, 8]),
        2880,
        "3200 minus 10%"
    );
}
