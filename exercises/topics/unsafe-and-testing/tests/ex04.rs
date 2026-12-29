use unsafe_and_testing::ex04::*;

#[test]
fn good_names_are_cleaned_up() {
    assert_eq!(
        normalize_username("  Grace_99 "),
        Ok("grace_99".to_string()),
        "trim and lowercase"
    );
}

#[test]
fn empty_names() {
    assert_eq!(normalize_username(""), Err(UsernameError::Empty), "empty");
    assert_eq!(
        normalize_username("   "),
        Err(UsernameError::Empty),
        "only spaces"
    );
}

#[test]
fn length_limit() {
    assert!(
        normalize_username("abcdefghijkl").is_ok(),
        "12 characters are allowed"
    );
    assert_eq!(
        normalize_username("abcdefghijklm"),
        Err(UsernameError::TooLong),
        "13 characters are too many"
    );
}

#[test]
fn bad_characters() {
    assert_eq!(
        normalize_username("bob smith"),
        Err(UsernameError::BadCharacter(' ')),
        "a space in the middle"
    );
    assert_eq!(
        normalize_username("zoë!"),
        Err(UsernameError::BadCharacter('ë')),
        "report the first bad character"
    );
}
