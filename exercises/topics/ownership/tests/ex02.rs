use ownership::ex02::*;

fn sample() -> Vec<String> {
    vec!["to".to_string(), "be".to_string(), "borrowed".to_string()]
}

#[test]
fn adds_up_lengths() {
    let words = sample();
    assert_eq!(total_chars(&words), 12, "2 + 2 + 8");
    assert_eq!(words.len(), 3, "we only lent the list, so it is still here");
}

#[test]
fn empty_list_is_zero() {
    assert_eq!(total_chars(&Vec::new()), 0, "nothing to add");
}

#[test]
fn counts_long_words() {
    let words = sample();
    assert_eq!(count_longer_than(&words, 2), 1, "only 'borrowed'");
    assert_eq!(
        count_longer_than(&words, 1),
        3,
        "all three are longer than 1"
    );
}

#[test]
fn report_gives_the_words_back() {
    let (text, words) = report(sample());
    assert_eq!(text, "3 words, 12 chars", "check the format");
    assert_eq!(words, sample(), "the same words come back");
}
