use unsafe_and_testing::ex02::*;

#[test]
fn ordinary_percentages() {
    assert_eq!(percent(1, 4), 25, "a quarter");
    assert_eq!(percent(2, 3), 66, "round down");
    assert_eq!(percent(0, 7), 0, "nothing out of seven");
}

#[test]
fn huge_numbers_do_not_overflow() {
    assert_eq!(percent(u32::MAX, u32::MAX), 100, "all of a very big number");
}

// The test passes only if the code panics AND the message contains this text.
#[test]
#[should_panic(expected = "whole must not be zero")]
fn zero_whole_panics() {
    percent(0, 0);
}

#[test]
#[should_panic(expected = "part must not exceed whole")]
fn too_large_part_panics() {
    percent(5, 4);
}

#[test]
fn checked_version_never_panics() {
    assert_eq!(checked_percent(1, 2), Some(50), "a half");
    assert_eq!(checked_percent(1, 0), None, "zero whole");
    assert_eq!(checked_percent(3, 2), None, "part too large");
}
