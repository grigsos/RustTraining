use idioms::ex03::*;

const MENU: &[(&str, u32)] = &[("tea", 3), ("coffee", 4), ("water", 0)];

#[test]
fn finds_a_price() {
    assert_eq!(price_of(MENU, "coffee"), Some(4), "coffee costs 4");
}

#[test]
fn free_is_not_missing() {
    assert_eq!(price_of(MENU, "water"), Some(0), "0 is a real price");
    assert_eq!(price_of(MENU, "cake"), None, "no cake on the menu");
}

#[test]
fn average_rounds_down() {
    assert_eq!(average_price(MENU), Some(2), "7 / 3 rounded down");
}

#[test]
fn empty_menu_does_not_panic() {
    assert_eq!(average_price(&[]), None, "the clumsy version divides by 0");
}

#[test]
fn receipt_lines() {
    assert_eq!(receipt_line(MENU, "tea"), "tea: 3", "item on the menu");
    assert_eq!(receipt_line(MENU, "cake"), "cake: not sold", "missing item");
}
