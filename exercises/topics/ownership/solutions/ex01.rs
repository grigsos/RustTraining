//! Solution 01: moves and `clone`.

/// Ownership goes in with the argument and comes back with the return value.
pub fn add_item(mut items: Vec<String>, item: String) -> Vec<String> {
    // `mut` is allowed here: we own the list, so we may change it.
    items.push(item); // `item` moves into the list
    items
}

/// Clone first, then change only the clone.
pub fn with_extra(items: Vec<String>, extra: String) -> (Vec<String>, Vec<String>) {
    let mut bigger = items.clone();
    bigger.push(extra);
    (items, bigger)
}

/// One clone is enough: the last use can take the original.
pub fn fix_me(name: String) -> (String, String) {
    let first = name.clone();
    let second = name;
    (first, second)
}
