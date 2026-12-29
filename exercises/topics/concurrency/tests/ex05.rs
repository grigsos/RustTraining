use concurrency::ex05::*;

#[test]
fn cubes_keep_their_order() {
    assert_eq!(cubes(&[3, 1, 2]), vec![27, 1, 8], "same order as the input");
}

#[test]
fn cubes_of_many_numbers() {
    let numbers: Vec<u64> = (0..1000).collect();
    let result = cubes(&numbers);
    assert_eq!(result.len(), 1000, "one result per number");
    assert_eq!(result[999], 999 * 999 * 999, "last result belongs to 999");
}

#[test]
fn counts_long_words() {
    let words = ["a", "crab", "rust", "go", "ferris"];
    assert_eq!(count_long_words(&words, 4), 3, "crab, rust and ferris");
    assert_eq!(count_long_words(&words, 10), 0, "none is that long");
}

#[test]
fn sums_even_squares() {
    assert_eq!(sum_of_even_squares(6), 56, "4 + 16 + 36");
    assert_eq!(sum_of_even_squares(1), 0, "no even number up to 1");
}
