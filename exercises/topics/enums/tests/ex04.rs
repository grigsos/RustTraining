use enums::ex04::*;

#[test]
fn known_items() {
    assert_eq!(price_of("apple"), Some(40), "apple is sold");
    assert_eq!(price_of("bread"), Some(250), "bread is sold");
}

#[test]
fn unknown_item() {
    assert_eq!(price_of("soap"), None, "soap is not on the list");
}

#[test]
fn texts() {
    assert_eq!(price_text("milk"), "milk: 120 cents", "sold item");
    assert_eq!(price_text("soap"), "soap: not sold", "missing item");
}

#[test]
fn total_of_basket() {
    let basket = ["apple", "milk", "apple"];
    assert_eq!(basket_total(&basket), 200, "40 + 120 + 40");
}

#[test]
fn total_skips_unknown() {
    assert_eq!(basket_total(&["soap", "bread"]), 250, "only bread counts");
    assert_eq!(basket_total(&[]), 0, "an empty basket costs nothing");
}
