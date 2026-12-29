use closures_and_iterators::ex05::*;

#[test]
fn next_gives_each_value_then_none() {
    let mut halves = Halvings::new(5);
    assert_eq!(halves.next(), Some(5), "starts with n itself");
    assert_eq!(halves.next(), Some(2), "5 / 2 is 2");
    assert_eq!(halves.next(), Some(1), "2 / 2 is 1");
    assert_eq!(halves.next(), None, "0 is not yielded");
    assert_eq!(halves.next(), None, "it stays finished");
}

#[test]
fn adapters_come_for_free() {
    let total: u32 = Halvings::new(8).sum();
    assert_eq!(total, 15, "8 + 4 + 2 + 1");
}

#[test]
fn counts_the_values() {
    assert_eq!(halving_count(8), 4, "8, 4, 2, 1");
    assert_eq!(halving_count(0), 0, "nothing to yield for 0");
}

#[test]
fn keeps_the_odd_ones() {
    assert_eq!(odd_halvings(13), vec![13, 3, 1], "13, 6, 3, 1");
}
