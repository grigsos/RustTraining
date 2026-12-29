use idioms::ex01::*;

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| w.to_string()).collect()
}

#[test]
fn adds_only_passing_scores() {
    assert_eq!(
        total_passing(&[80, 20, 50, 49]),
        130,
        "50 passes, 49 does not"
    );
}

#[test]
fn no_scores() {
    assert_eq!(total_passing(&[]), 0, "an empty sum is 0");
}

#[test]
fn finds_the_longest() {
    let list = words(&["ox", "giraffe", "cat"]);
    assert_eq!(longest_word(&list), Some("giraffe"), "7 letters beats 3");
}

#[test]
fn tie_keeps_the_first() {
    let list = words(&["a", "cat", "dog"]);
    assert_eq!(longest_word(&list), Some("cat"), "cat came before dog");
}

#[test]
fn empty_list_does_not_panic() {
    assert_eq!(longest_word(&[]), None, "the clumsy version panics here");
}
