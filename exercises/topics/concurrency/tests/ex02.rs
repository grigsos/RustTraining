use concurrency::ex02::*;

#[test]
fn handle_gives_the_sum() {
    let handle = spawn_total(vec![10, 20, 30]);
    assert_eq!(
        handle.join().unwrap(),
        60,
        "join returns what the thread computed"
    );
}

#[test]
fn two_threads_at_once() {
    let a = spawn_total(vec![1, 2]);
    let b = spawn_total(Vec::new());
    assert_eq!(b.join().unwrap(), 0, "an empty list sums to 0");
    assert_eq!(a.join().unwrap(), 3, "handles can be joined in any order");
}

#[test]
fn shouts_in_order() {
    let words = vec!["ada".to_string(), "bob".to_string(), "cy".to_string()];
    assert_eq!(
        shout_all(words),
        vec!["ADA!", "BOB!", "CY!"],
        "upper-case, add !, keep the input order"
    );
}

#[test]
fn no_words_no_results() {
    assert!(shout_all(Vec::new()).is_empty(), "nothing in, nothing out");
}
