use ownership::ex03::*;

#[test]
fn everyone_gets_the_bonus() {
    let mut scores = vec![1, 2, 3];
    add_bonus(&mut scores, 10);
    assert_eq!(scores, vec![11, 12, 13], "the caller's list must change");
}

#[test]
fn bonus_on_empty_list() {
    let mut scores = Vec::new();
    add_bonus(&mut scores, 5);
    assert!(scores.is_empty(), "nothing should be added");
}

#[test]
fn first_name_is_repeated() {
    let mut names = vec!["Ada".to_string(), "Grace".to_string()];
    add_then_repeat_first(&mut names, "Linus".to_string());
    assert_eq!(
        names,
        ["Ada", "Grace", "Linus", "Ada"],
        "newcomer, then Ada again"
    );
}

#[test]
fn points_move_from_first_to_second() {
    let mut scores = vec![10, 20, 30];
    move_points(&mut scores, 4);
    assert_eq!(scores, vec![6, 24, 30], "4 points move, the third stays");
}
