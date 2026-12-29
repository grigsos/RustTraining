use closures_and_iterators::ex01::*;

#[test]
fn applies_a_closure_twice() {
    assert_eq!(apply_twice(|x| x * 3, 2), 18, "2 -> 6 -> 18");
    let step = 10;
    assert_eq!(
        apply_twice(|x| x + step, 1),
        21,
        "the closure captures `step`"
    );
}

#[test]
fn adders_remember_their_own_number() {
    let add_one = make_adder(1);
    let add_ten = make_adder(10);
    assert_eq!(add_one(5), 6, "add_one adds 1");
    assert_eq!(add_ten(5), 15, "add_ten adds 10");
}

#[test]
fn tagger_can_be_reused() {
    let warn = make_tagger(String::from("warn"));
    assert_eq!(
        warn("disk full"),
        "[warn] disk full",
        "tag goes in brackets"
    );
    assert_eq!(warn("retrying"), "[warn] retrying", "second call works too");
}

#[test]
fn repeat_lets_the_closure_change_a_vec() {
    let mut seen = Vec::new();
    repeat(3, |i| seen.push(i));
    assert_eq!(seen, vec![0, 1, 2], "called with 0, 1, 2 in order");
}

#[test]
fn repeat_zero_times() {
    let mut calls = 0;
    repeat(0, |_| calls += 1);
    assert_eq!(calls, 0, "the closure must not run");
}
