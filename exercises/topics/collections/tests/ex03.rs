use collections::ex03::*;

fn rect(width: u32, height: u32) -> Rectangle {
    Rectangle { width, height }
}

#[test]
fn makes_a_square() {
    assert_eq!(Rectangle::square(3), rect(3, 3), "both sides are 3");
}

#[test]
fn computes_area() {
    assert_eq!(rect(4, 5).area(), 20, "4 * 5");
}

#[test]
fn holds_smaller_and_equal() {
    assert!(rect(5, 4).can_hold(&rect(3, 2)), "smaller fits");
    assert!(rect(5, 4).can_hold(&rect(5, 4)), "equal sides fit");
}

#[test]
fn rejects_too_wide_or_tall() {
    assert!(!rect(5, 4).can_hold(&rect(6, 1)), "too wide");
    assert!(!rect(5, 4).can_hold(&rect(1, 5)), "too tall");
}

#[test]
fn scales_in_place() {
    let mut r = rect(2, 3);
    r.scale(10);
    assert_eq!(r, rect(20, 30), "scale changes r itself");
}
