use basics::ex01::*;

#[test]
fn adds_two_numbers() {
    assert_eq!(add(2, 3), 5, "add(2, 3) should be 5");
    assert_eq!(add(-10, 4), -6, "negative numbers must work too");
}

#[test]
fn squares_a_number() {
    assert_eq!(square(5), 25, "square(5) should be 25");
    assert_eq!(square(-3), 9, "a negative times a negative is positive");
}

#[test]
fn formats_a_ticket() {
    assert_eq!(
        ticket(7, 12.5),
        "Ticket #7: 12.50 EUR",
        "check the spaces, and show two decimals with {{price:.2}}"
    );
}

#[test]
fn rounds_the_price_to_two_decimals() {
    assert_eq!(
        ticket(12, 4.4567),
        "Ticket #12: 4.46 EUR",
        "the price should have exactly two decimals"
    );
}
