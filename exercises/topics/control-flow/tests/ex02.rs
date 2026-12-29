use control_flow::ex02::*;

#[test]
fn multiples_of_three() {
    assert_eq!(sum_multiples(10, 3), 18, "3 + 6 + 9");
}

#[test]
fn limit_is_included() {
    assert_eq!(sum_multiples(10, 5), 15, "5 + 10: use ..= to include 10");
}

#[test]
fn nothing_to_add() {
    assert_eq!(sum_multiples(0, 2), 0, "the range 1..=0 is empty");
    assert_eq!(sum_multiples(4, 7), 0, "no multiple of 7 up to 4");
}

#[test]
fn collatz_from_one() {
    assert_eq!(collatz_steps(1), 0, "already at 1, so zero steps");
}

#[test]
fn collatz_longer() {
    assert_eq!(collatz_steps(6), 8, "6 3 10 5 16 8 4 2 1");
    assert_eq!(collatz_steps(27), 111, "27 takes a long detour");
}
