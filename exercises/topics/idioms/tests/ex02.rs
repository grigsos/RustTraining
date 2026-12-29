use idioms::ex02::*;

#[test]
fn greets_by_name() {
    assert_eq!(greeting("Ada"), "Hello, Ada!", "a literal works as &str");
    let owned = String::from("  Grace  ");
    assert_eq!(greeting(&owned), "Hello, Grace!", "trim the spaces");
    assert_eq!(owned, "  Grace  ", "the caller still owns the String");
}

#[test]
fn blank_name_is_a_stranger() {
    assert_eq!(greeting(""), "Hello, stranger!", "empty name");
    assert_eq!(greeting("   "), "Hello, stranger!", "only spaces");
}

#[test]
fn simple_initials() {
    assert_eq!(initials("ada lovelace"), "AL", "upper-case first letters");
}

#[test]
fn extra_spaces_do_not_panic() {
    assert_eq!(initials("  alan   turing "), "AT", "skip empty pieces");
    assert_eq!(initials(""), "", "no words, no initials");
}

#[test]
fn non_ascii_does_not_panic() {
    assert_eq!(initials("émile zola"), "ÉZ", "é is one char but two bytes");
}
