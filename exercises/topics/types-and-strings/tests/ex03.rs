use types_and_strings::ex03::*;

#[test]
fn username_is_trimmed_and_lowercased() {
    assert_eq!(
        clean_username("  Alice \n"),
        "alice",
        "trim the whitespace and lowercase the rest"
    );
}

#[test]
fn accepts_a_borrowed_string_too() {
    let typed = String::from("BOB");
    assert_eq!(clean_username(&typed), "bob", "&String works as &str");
}

#[test]
fn path_has_one_slash_in_the_middle() {
    assert_eq!(
        join_path("docs", "a.txt"),
        "docs/a.txt",
        "expected folder, then '/', then name"
    );
}

#[test]
fn first_word_skips_leading_spaces() {
    assert_eq!(
        first_word("  git commit -m"),
        "git",
        "the first word is \"git\""
    );
}

#[test]
fn first_word_of_a_blank_line() {
    assert_eq!(first_word("   "), "", "no words means an empty string");
}
