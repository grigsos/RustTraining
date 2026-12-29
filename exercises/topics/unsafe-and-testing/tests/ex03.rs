use unsafe_and_testing::ex03::*;

#[test]
fn shipping_table() {
    // (input, expected): add a row to add a case.
    let cases = [
        (0, None),
        (1, Some(4)),
        (500, Some(4)),
        (501, Some(7)),
        (2000, Some(7)),
        (2001, Some(15)),
        (20_000, Some(15)),
        (20_001, None),
    ];
    for (grams, expected) in cases {
        // The message says which row failed.
        assert_eq!(shipping_cost(grams), expected, "shipping_cost({grams})");
    }
}

#[test]
fn slugs_from_ordinary_titles() {
    let cases = [
        ("Hello World", "hello-world"),
        ("Rust 2024", "rust-2024"),
        ("already-a-slug", "already-a-slug"),
    ];
    for (title, expected) in cases {
        assert_eq!(slugify(title), expected, "slugify({title:?})");
    }
}

#[test]
fn slugs_from_awkward_titles() {
    let cases = [
        ("", ""),
        ("!!!", ""),
        ("  spaced   out  ", "spaced-out"),
        ("What's new?", "what-s-new"),
        ("café au lait", "caf-au-lait"),
    ];
    for (title, expected) in cases {
        assert_eq!(slugify(title), expected, "slugify({title:?})");
    }
}
