use closures_and_iterators::ex02::*;

fn owned(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

#[test]
fn squares_only_the_evens() {
    let numbers = vec![1, 2, 3, 4, -6];
    assert_eq!(
        even_squares(&numbers),
        vec![4, 16, 36],
        "2, 4 and -6 are even"
    );
}

#[test]
fn no_evens_gives_an_empty_vec() {
    assert_eq!(
        even_squares(&[1, 3, 5]),
        Vec::<i32>::new(),
        "nothing is even"
    );
}

#[test]
fn shout_leaves_the_input_alone() {
    let words = owned(&["hi", "there"]);
    assert_eq!(
        shout(&words),
        owned(&["HI!", "THERE!"]),
        "upper case plus !"
    );
    assert_eq!(
        words,
        owned(&["hi", "there"]),
        "the originals are unchanged"
    );
}

#[test]
fn keeps_words_that_are_long_enough() {
    let words = owned(&["a", "crab", "is", "rusty"]);
    assert_eq!(
        keep_long(words, 4),
        owned(&["crab", "rusty"]),
        "length 4 counts as long enough"
    );
}
