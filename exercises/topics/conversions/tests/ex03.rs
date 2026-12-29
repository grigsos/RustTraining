use conversions::ex03::*;

#[test]
fn user_from_str_slice() {
    assert_eq!(User::new("  ada ").name, "ada", "trim the spaces");
}

#[test]
fn user_from_owned_string() {
    let name = String::from("grace\n");
    assert_eq!(User::new(name).name, "grace", "a String works too");
}

#[test]
fn shout_takes_both_kinds_of_string() {
    let owned = String::from("hi");
    assert_eq!(shout(&owned), "HI!", "a borrowed String works");
    assert_eq!(shout("bye"), "BYE!", "a string literal works");
    assert_eq!(owned, "hi", "shout only borrowed it");
}

#[test]
fn counts_characters_not_bytes() {
    assert_eq!(total_chars(&["héllo", "ok"]), 7, "é is one character");
}

#[test]
fn counts_owned_strings_and_empty_lists() {
    let words = vec![String::from("abc"), String::from("de")];
    assert_eq!(total_chars(&words), 5, "3 + 2");
    let none: [&str; 0] = [];
    assert_eq!(total_chars(&none), 0, "no words, no characters");
}
