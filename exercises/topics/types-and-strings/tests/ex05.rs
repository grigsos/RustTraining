use types_and_strings::ex05::*;

#[test]
fn ticket_codes_are_zero_padded() {
    assert_eq!(ticket_code(42), "#00042", "pad to 5 digits after the '#'");
    assert_eq!(ticket_code(123456), "#123456", "long numbers are not cut");
}

#[test]
fn colours_use_two_hex_digits_each() {
    assert_eq!(hex_colour(255, 136, 0), "#ff8800", "0 must print as 00");
}

#[test]
fn menu_lines_line_up() {
    assert_eq!(
        menu_line("tea", 2.5),
        "tea     |   2.50",
        "item: 8 wide, left. price: 7 wide, right, 2 decimals"
    );
    assert_eq!(menu_line("espresso", 12.0), "espresso|  12.00");
}

#[test]
fn progress_shows_one_decimal() {
    assert_eq!(progress(3, 8), "3/8 (37.5%)", "divide as f64, not integers");
    assert_eq!(progress(2, 3), "2/3 (66.7%)", "{{:.1}} rounds for you");
}
