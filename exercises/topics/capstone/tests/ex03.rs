use capstone::ex03::*;

fn item(description: &str, cents: u32, category: Category) -> Expense {
    Expense {
        description: description.to_string(),
        cents,
        category,
    }
}

fn sample() -> Vec<Expense> {
    vec![
        item("lunch", 1250, Category::Food),
        item("train", 3000, Category::Travel),
        item("coffee", 350, Category::Food),
    ]
}

#[test]
fn totals_everything() {
    assert_eq!(total(&sample()), 4600);
    assert_eq!(total(&[]), 0, "an empty list sums to 0");
}

#[test]
fn totals_per_category() {
    let totals = total_by_category(&sample());
    assert_eq!(totals.get(&Category::Food), Some(&1600), "1250 + 350");
    assert_eq!(totals.get(&Category::Travel), Some(&3000));
    assert_eq!(totals.len(), 2, "leave out unused categories");
}

#[test]
fn finds_the_largest() {
    let list = sample();
    assert_eq!(largest(&list), Some(&list[1]), "the train costs most");
    assert_eq!(largest(&[]), None, "nothing in an empty list");
}

#[test]
fn lists_descriptions_in_order() {
    let list = sample();
    assert_eq!(
        descriptions_in(&list, Category::Food),
        vec!["lunch", "coffee"]
    );
    assert!(descriptions_in(&list, Category::Rent).is_empty());
}

#[test]
fn ranks_by_total_then_category() {
    let list = vec![
        item("d", 100, Category::Other),
        item("a", 100, Category::Food),
        item("c", 500, Category::Rent),
        item("b", 100, Category::Travel),
    ];
    assert_eq!(
        ranked(&list),
        vec![
            (Category::Rent, 500),
            (Category::Food, 100),
            (Category::Travel, 100),
            (Category::Other, 100),
        ],
        "biggest first, ties in category order"
    );
}
