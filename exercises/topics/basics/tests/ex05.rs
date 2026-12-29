use basics::ex05::*;

#[test]
fn writes_cents_as_euros() {
    assert_eq!(euros(1205), "12.05", "keep the zero in front of the 5");
    assert_eq!(euros(50), "0.50", "less than one euro starts with 0");
}

#[test]
fn discounts_large_orders_only() {
    assert_eq!(discount(1999), 0, "19.99 is just too small");
    assert_eq!(discount(2000), 200, "20.00 gets 10% off");
    assert_eq!(discount(2005), 200, "the discount is rounded down");
}

#[test]
fn applies_discount_then_member_reduction() {
    assert_eq!(total(10, 300, false), 2700, "30.00 minus 10%");
    assert_eq!(total(10, 300, true), 2600, "then 1.00 off for members");
}

#[test]
fn small_member_orders_never_go_below_zero() {
    assert_eq!(total(1, 80, true), 80, "under 1.00: no member reduction");
    assert_eq!(total(1, 100, true), 0, "exactly 1.00 becomes free");
}

#[test]
fn prints_a_receipt_line() {
    assert_eq!(
        receipt(2, 250, false),
        "2 x 2.50 = 5.00 EUR",
        "check the format: quantity x price = total EUR"
    );
    assert_eq!(receipt(10, 300, true), "10 x 3.00 = 26.00 EUR", "member");
}
