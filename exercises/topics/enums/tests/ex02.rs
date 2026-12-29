use enums::ex02::*;

fn home(floor: u32) -> Delivery {
    Delivery::Home {
        street: "Main Street".to_string(),
        floor,
    }
}

#[test]
fn pickup_is_free() {
    assert_eq!(fee(&Delivery::Pickup), 0, "pickup costs nothing");
}

#[test]
fn locker_fee_is_fixed() {
    assert_eq!(fee(&Delivery::Locker(1)), 2, "any locker costs 2");
    assert_eq!(fee(&Delivery::Locker(99)), 2, "the number does not matter");
}

#[test]
fn home_fee_grows_with_floor() {
    assert_eq!(fee(&home(0)), 5, "ground floor is just the base fee");
    assert_eq!(fee(&home(3)), 8, "5 plus 3 floors");
}

#[test]
fn short_labels() {
    assert_eq!(label(&Delivery::Pickup), "pickup", "plain word");
    assert_eq!(
        label(&Delivery::Locker(7)),
        "locker 7",
        "include the number"
    );
}

#[test]
fn home_label() {
    assert_eq!(
        label(&home(3)),
        "Main Street, floor 3",
        "street, then floor"
    );
}
