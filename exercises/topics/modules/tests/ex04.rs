// `Product` and `Cart` arrive here through the `pub use` lines. The modules
// `catalog` and `checkout` are private and cannot be named from this file.
use modules::ex04::*;

#[test]
fn product_keeps_its_name() {
    assert_eq!(Product::new("tea", 300).name(), "tea", "the name is stored");
}

#[test]
fn empty_cart() {
    let cart = Cart::with_limit(3);
    assert_eq!(cart.total_cents(), 0, "nothing added yet");
    assert_eq!(cart.summary(), "", "no names to join");
}

#[test]
fn adds_products() {
    let tea = Product::new("tea", 300);
    let mug = Product::new("mug", 900);
    let mut cart = Cart::with_limit(3);
    assert!(cart.add(&tea), "there is room for tea");
    assert!(cart.add(&mug), "there is room for a mug");
    assert!(cart.add(&tea), "the same product may be added twice");
    assert_eq!(cart.total_cents(), 1500, "300 + 900 + 300");
    assert_eq!(cart.summary(), "tea, mug, tea", "names in the order added");
}

#[test]
fn full_cart_refuses() {
    let tea = Product::new("tea", 300);
    let mut cart = Cart::with_limit(1);
    assert!(cart.add(&tea), "the first one fits");
    assert!(!cart.add(&tea), "the cart is full");
    assert_eq!(cart.total_cents(), 300, "a refused product costs nothing");
}
