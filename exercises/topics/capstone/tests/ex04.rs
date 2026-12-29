use capstone::ex04::*;

fn lunch() -> Expense {
    Expense {
        description: "lunch".to_string(),
        cents: 1250,
        category: Category::Food,
    }
}

const LUNCH: &str = r#"[{"description":"lunch","cents":1250,"category":"food"}]"#;

#[test]
fn saves_with_lowercase_category() {
    let json = to_json(&[lunch()]).unwrap();
    assert_eq!(json, LUNCH, "compact JSON, fields in struct order");
}

#[test]
fn loads_what_was_saved() {
    let loaded = from_json(LUNCH).unwrap();
    assert_eq!(loaded, vec![lunch()], "a round trip keeps everything");
}

#[test]
fn bad_input_is_a_json_error() {
    for text in [
        "not json",
        r#"[{"cents":1}]"#,
        r#"[{"description":"x","cents":1,"category":"toys"}]"#,
    ] {
        assert!(
            matches!(from_json(text), Err(StorageError::Json(_))),
            "{text} should give StorageError::Json"
        );
    }
}

#[test]
fn zero_amount_is_rejected() {
    let text = r#"[{"description":"free","cents":0,"category":"other"}]"#;
    assert!(
        matches!(from_json(text), Err(StorageError::ZeroAmount(d)) if d == "free"),
        "name the expense with the zero amount"
    );
}

#[test]
fn append_starts_from_blank_and_grows() {
    let one = append("  ", lunch()).unwrap();
    assert_eq!(one, LUNCH, "blank text is an empty list");
    let two = append(&one, lunch()).unwrap();
    assert_eq!(from_json(&two).unwrap().len(), 2);
    assert!(append("{", lunch()).is_err(), "do not overwrite bad data");
}
