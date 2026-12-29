use basics::ex02::*;

#[test]
fn bills_an_order() {
    assert_eq!(bill(2, 1), 10, "2 coffees (6) plus 1 cake (4) is 10");
    assert_eq!(bill(0, 3), 12, "3 cakes and no coffee is 12");
}

#[test]
fn empty_order_is_free() {
    assert_eq!(bill(0, 0), 0, "nothing ordered, nothing to pay");
}

#[test]
fn adds_the_bonus_before_doubling() {
    assert_eq!(final_score(10, 5), 30, "(10 + 5) * 2 is 30, not 10 + 5 * 2");
    assert_eq!(final_score(4, -4), 0, "a negative bonus is allowed");
}

#[test]
fn swaps_the_values() {
    assert_eq!(swapped(1, 2), "a=2, b=1", "a and b should trade places");
    assert_eq!(swapped(7, 7), "a=7, b=7", "equal values look the same");
}
