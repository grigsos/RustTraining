use ownership::ex01::*;

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn item_is_added_at_the_end() {
    let got = add_item(list(&["milk"]), "eggs".to_string());
    assert_eq!(got, list(&["milk", "eggs"]), "eggs goes after milk");
}

#[test]
fn works_on_an_empty_list() {
    let got = add_item(Vec::new(), "tea".to_string());
    assert_eq!(got, list(&["tea"]), "the only item is tea");
}

#[test]
fn original_is_unchanged() {
    let (original, bigger) = with_extra(list(&["a"]), "b".to_string());
    assert_eq!(
        original,
        list(&["a"]),
        "the original must not get the extra"
    );
    assert_eq!(bigger, list(&["a", "b"]), "the copy gets the extra");
}

#[test]
fn name_twice() {
    let (first, second) = fix_me("Ada".to_string());
    assert_eq!(first, "Ada", "first copy");
    assert_eq!(second, "Ada", "second copy");
}
