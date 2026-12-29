use std::sync::{Arc, Mutex};

use concurrency::ex03::*;

#[test]
fn never_oversells() {
    let stock = Arc::new(Mutex::new(5));
    assert_eq!(
        sell_tickets(Arc::clone(&stock), 20),
        5,
        "only 5 tickets exist"
    );
    assert_eq!(*stock.lock().unwrap(), 0, "the shared stock is now empty");
}

#[test]
fn leftovers_stay_in_stock() {
    let stock = Arc::new(Mutex::new(10));
    assert_eq!(
        sell_tickets(Arc::clone(&stock), 3),
        3,
        "all 3 customers are served"
    );
    assert_eq!(*stock.lock().unwrap(), 7, "10 - 3 = 7 tickets remain");
}

#[test]
fn everyone_is_welcomed() {
    let names = vec!["Zoe".to_string(), "Amir".to_string(), "Lin".to_string()];
    assert_eq!(
        guest_list(names),
        vec!["Welcome, Amir", "Welcome, Lin", "Welcome, Zoe"],
        "one greeting per name, sorted"
    );
}

#[test]
fn empty_party() {
    assert!(guest_list(Vec::new()).is_empty(), "no names, no greetings");
}
