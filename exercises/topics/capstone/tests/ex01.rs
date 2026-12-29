use capstone::ex01::*;

#[test]
fn categories_print_in_lowercase() {
    assert_eq!(Category::Food.to_string(), "food", "Food prints as food");
    assert_eq!(Category::Travel.to_string(), "travel");
    assert_eq!(Category::Rent.to_string(), "rent");
    assert_eq!(Category::Other.to_string(), "other");
}

#[test]
fn food_and_rent_are_essential() {
    assert!(Category::Food.is_essential(), "food is essential");
    assert!(Category::Rent.is_essential(), "rent is essential");
    assert!(!Category::Travel.is_essential(), "travel is not");
    assert!(!Category::Other.is_essential(), "other is not");
}

#[test]
fn new_trims_the_description() {
    let e = Expense::new("  lunch  ", 1250, Category::Food);
    assert_eq!(e.description, "lunch", "trim the surrounding spaces");
    assert_eq!(e.cents, 1250);
    assert_eq!(e.category, Category::Food);
}

#[test]
fn expense_prints_as_one_line() {
    let e = Expense::new("lunch", 1250, Category::Food);
    assert_eq!(e.to_string(), "12.50 food: lunch");
}

#[test]
fn small_amounts_keep_two_decimals() {
    let e = Expense::new("gum", 5, Category::Other);
    assert_eq!(e.to_string(), "0.05 other: gum", "5 cents is 0.05");
}
