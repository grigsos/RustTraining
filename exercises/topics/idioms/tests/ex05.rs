use idioms::ex05::*;

#[test]
fn parses_a_sale() {
    let expected = Some(Sale {
        item: "tea",
        quantity: 2,
    });
    assert_eq!(parse_sale("  tea   2 "), expected, "extra spaces are fine");
}

#[test]
fn rejects_bad_lines() {
    for line in ["", "tea", "tea two", "tea 2 3", "tea -1"] {
        assert_eq!(parse_sale(line), None, "line {line:?}");
    }
}

#[test]
fn totals_add_up_per_item() {
    let map = totals("tea 2\nbun 1\noops\ntea 3");
    assert_eq!(map.get("tea"), Some(&5), "2 + 3");
    assert_eq!(map.get("bun"), Some(&1), "one bun");
    assert_eq!(map.len(), 2, "the bad line is ignored");
}

#[test]
fn reports_the_best_seller() {
    assert_eq!(report("bun 1\ntea 2\ntea 3"), "best: tea (5)", "tea wins");
}

#[test]
fn tie_goes_to_first_in_alphabet() {
    assert_eq!(report("tea 2\nbun 2"), "best: bun (2)", "bun before tea");
}

#[test]
fn empty_or_broken_log_does_not_panic() {
    assert_eq!(report(""), "no sales", "empty log");
    assert_eq!(report("garbage\n\n"), "no sales", "nothing usable");
}
