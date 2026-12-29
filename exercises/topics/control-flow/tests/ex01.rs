use control_flow::ex01::*;

#[test]
fn small_children_go_free() {
    assert_eq!(ticket_price(0, false), 0, "a baby pays nothing");
    assert_eq!(ticket_price(5, true), 0, "the under-6 rule comes first");
}

#[test]
fn reduced_price() {
    assert_eq!(ticket_price(65, false), 8, "65 counts as a senior");
    assert_eq!(ticket_price(20, true), 8, "students pay 8");
}

#[test]
fn full_price() {
    assert_eq!(ticket_price(6, false), 12, "6 is no longer free");
    assert_eq!(ticket_price(64, false), 12, "64 is not yet a senior");
}

#[test]
fn labels() {
    assert_eq!(ticket_label(0), "free", "a price of 0 is free");
    assert_eq!(ticket_label(8), "paid", "any other price is paid");
}
