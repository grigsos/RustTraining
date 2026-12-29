use traits_and_generics::ex05::*;

#[test]
fn flat_discount() {
    assert_eq!(Flat(300).apply(1000), 700, "300 cents off");
    assert_eq!(Flat(300).apply(100), 0, "a price never goes below 0");
}

#[test]
fn percent_discount() {
    assert_eq!(Percent(25).apply(1000), 750, "a quarter off");
    assert_eq!(Percent(100).apply(999), 0, "everything off");
}

#[test]
fn checkout_applies_in_order() {
    let flat_first: [Box<dyn Discount>; 2] = [Box::new(Flat(500)), Box::new(Percent(10))];
    let percent_first: Vec<Box<dyn Discount>> = vec![Box::new(Percent(10)), Box::new(Flat(500))];
    assert_eq!(checkout(2000, &flat_first), 1350, "(2000 - 500) - 10%");
    assert_eq!(checkout(2000, &percent_first), 1300, "(2000 - 10%) - 500");
    assert_eq!(checkout(2000, &[]), 2000, "no discounts, same price");
}

#[test]
fn known_codes() {
    let welcome = from_code("WELCOME").expect("\"WELCOME\" is a valid code");
    assert_eq!(welcome.apply(2000), 1500, "500 cents off");
    let sale = from_code("SALE").expect("\"SALE\" is a valid code");
    assert_eq!(sale.apply(2000), 1600, "20 percent off");
}

#[test]
fn unknown_code() {
    assert!(from_code("FREE").is_none(), "unknown codes give `None`");
}
