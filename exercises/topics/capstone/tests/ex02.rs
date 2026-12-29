use capstone::ex02::*;

#[test]
fn parses_a_good_line() {
    let e = parse_line("  12.50 food lunch   with Sam ").unwrap();
    assert_eq!(e.cents, 1250);
    assert_eq!(e.category, Category::Food);
    assert_eq!(e.description, "lunch with Sam", "join words with one space");
}

#[test]
fn amounts_with_zero_one_or_two_decimals() {
    assert_eq!(parse_amount("12"), Ok(1200), "no point means whole units");
    assert_eq!(parse_amount("12.5"), Ok(1250), ".5 is 50 cents");
    assert_eq!(parse_amount("0.05"), Ok(5), ".05 is 5 cents");
}

#[test]
fn rejects_bad_amounts() {
    for text in ["abc", "-5", "+5", "1.234", "1.", ".5", "1.2.3", "99999999"] {
        assert_eq!(
            parse_amount(text),
            Err(ParseError::BadAmount(text.to_string())),
            "{text:?} should be rejected"
        );
    }
}

#[test]
fn category_ignores_case() {
    assert_eq!("TrAvEl".parse(), Ok(Category::Travel));
    assert_eq!(
        "Toys".parse::<Category>(),
        Err(ParseError::UnknownCategory("Toys".to_string())),
        "keep the word as typed"
    );
}

#[test]
fn reports_what_is_missing() {
    assert_eq!(parse_line("   "), Err(ParseError::Empty));
    assert_eq!(parse_line("5"), Err(ParseError::MissingDescription));
    assert_eq!(parse_line("5 food"), Err(ParseError::MissingDescription));
}

#[test]
fn first_problem_wins() {
    assert_eq!(
        parse_line("x toys"),
        Err(ParseError::BadAmount("x".to_string())),
        "the amount comes first"
    );
}
