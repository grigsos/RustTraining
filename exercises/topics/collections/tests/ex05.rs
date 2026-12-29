use collections::ex05::*;
use std::collections::HashMap;

fn shop() -> HashMap<String, u32> {
    HashMap::from([
        ("pear".to_string(), 2),
        ("apple".to_string(), 1),
        ("fig".to_string(), 9),
    ])
}

#[test]
fn adds_new_and_existing_items() {
    let mut stock = HashMap::new();
    add_stock(&mut stock, "kiwi", 3);
    add_stock(&mut stock, "kiwi", 4);
    assert_eq!(
        stock.get("kiwi"),
        Some(&7),
        "3 + 4, not just the last amount"
    );
    assert_eq!(stock.len(), 1, "one item only");
}

#[test]
fn reads_quantities() {
    assert_eq!(quantity(&shop(), "fig"), 9, "fig is in stock");
    assert_eq!(quantity(&shop(), "mango"), 0, "a missing item counts as 0");
}

#[test]
fn lists_low_stock_sorted() {
    assert_eq!(
        low_stock(&shop(), 9),
        vec!["apple", "pear"],
        "below 9 only, alphabetical"
    );
}

#[test]
fn groups_words() {
    let groups = group_by_length(&["to", "tea", "at", "sun"]);
    assert_eq!(groups.len(), 2, "lengths 2 and 3");
    assert_eq!(
        groups.get(&2),
        Some(&vec!["to".to_string(), "at".to_string()]),
        "two-letter words in input order"
    );
    assert_eq!(
        groups.get(&3),
        Some(&vec!["tea".to_string(), "sun".to_string()]),
        "three-letter words in input order"
    );
}
