use control_flow::ex03::*;

#[test]
fn exact_power_is_kept() {
    assert_eq!(next_power_of_two(8), 8, "8 is already a power of two");
    assert_eq!(next_power_of_two(1), 1, "1 is 2 to the power 0");
}

#[test]
fn rounds_up() {
    assert_eq!(next_power_of_two(9), 16, "after 8 comes 16");
    assert_eq!(next_power_of_two(1000), 1024, "after 512 comes 1024");
}

#[test]
fn zero_gives_one() {
    assert_eq!(next_power_of_two(0), 1, "1 is already at least 0");
}

#[test]
fn delivery_is_added() {
    assert_eq!(bill_cents(1000), 1400, "small order: 1000 + 400");
    assert_eq!(bill_cents(3000), 3000, "3000 is enough for free delivery");
}

#[test]
fn discount_applies() {
    assert_eq!(bill_cents(5000), 4500, "10% off from 5000");
    assert_eq!(bill_cents(4999), 4999, "4999 gets no discount");
}
