use python_patterns::ex03::*;

fn shop() -> Stock {
    let mut stock = Stock::new();
    add_item(&mut stock, "apple", 10, 50);
    add_item(&mut stock, "pear", 2, 80);
    stock
}

#[test]
fn add_stores_an_item() {
    let expected = Item {
        quantity: 2,
        price_cents: 80,
    };
    assert_eq!(shop().get("pear"), Some(&expected));
}

#[test]
fn value_of_all_items() {
    assert_eq!(total_value(&shop()), 660, "10 * 50 + 2 * 80");
    assert_eq!(total_value(&Stock::new()), 0, "an empty shop is worth 0");
}

#[test]
fn selling_reduces_quantity() {
    let mut stock = shop();
    assert_eq!(sell(&mut stock, "apple", 3), Ok(150), "3 * 50");
    assert_eq!(stock["apple"].quantity, 7);
}

#[test]
fn selling_errors_change_nothing() {
    let mut stock = shop();
    let missing = sell(&mut stock, "kiwi", 1);
    assert_eq!(missing, Err("unknown item: kiwi".to_string()));
    let too_many = sell(&mut stock, "pear", 3);
    assert_eq!(too_many, Err("not enough pear".to_string()));
    assert_eq!(stock, shop(), "a failed sale must not change the stock");
}

#[test]
fn sold_out_is_sorted() {
    let mut stock = shop();
    assert!(sold_out(&stock).is_empty());
    assert_eq!(sell(&mut stock, "pear", 2), Ok(160));
    add_item(&mut stock, "fig", 0, 30);
    assert_eq!(sold_out(&stock), ["fig", "pear"], "sort the names");
}
