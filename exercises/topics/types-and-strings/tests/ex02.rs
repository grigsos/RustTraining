use types_and_strings::ex02::*;

#[test]
fn score_that_fits() {
    assert_eq!(
        add_score(10, 5),
        Some(15),
        "10 + 5 fits, so wrap it in Some"
    );
}

#[test]
fn score_that_does_not_fit() {
    assert_eq!(
        add_score(u32::MAX, 1),
        None,
        "u32::MAX + 1 overflows, so the answer is None"
    );
}

#[test]
fn volume_stops_at_the_top() {
    assert_eq!(volume_up(100, 20), 120, "normal addition below the limit");
    assert_eq!(volume_up(250, 20), 255, "the volume should stick at 255");
}

#[test]
fn tickets_wrap_around() {
    assert_eq!(next_ticket(41), 42, "the ticket after 41 is 42");
    assert_eq!(next_ticket(u16::MAX), 0, "after 65535 comes 0");
}

#[test]
fn order_totals() {
    assert_eq!(order_total(250, 4), 1000, "4 items at 250 is 1000");
    assert_eq!(
        order_total(u32::MAX, 2),
        0,
        "a total that does not fit should give 0, not panic"
    );
}
