use ownership::ex04::*;

#[test]
fn takes_the_first_word() {
    assert_eq!(
        first_word("hello big world"),
        "hello",
        "stop at the first space"
    );
    assert_eq!(first_word("  padded  "), "padded", "ignore leading spaces");
}

#[test]
fn no_words_gives_empty() {
    assert_eq!(first_word(""), "", "empty input");
    assert_eq!(first_word("   "), "", "only spaces");
}

#[test]
fn picks_the_longer_one() {
    assert_eq!(longer("ox", "horse"), "horse", "horse is longer");
    assert_eq!(longer("horse", "ox"), "horse", "order does not matter");
    assert_eq!(longer("ab", "cd"), "ab", "a tie gives the first one");
}

#[test]
fn finds_a_long_word() {
    let words = vec!["a".to_string(), "bird".to_string(), "flies".to_string()];
    assert_eq!(first_long(&words, 4), Some("bird"), "bird comes first");
    assert_eq!(first_long(&words, 9), None, "no word is that long");
}
