//! Solution 02: borrow instead of `String` and `clone`.

/// "Hello, NAME!", or a greeting for a stranger.
pub fn greeting(name: &str) -> String {
    // `trim` returns a slice of the same text: nothing is copied.
    let name = match name.trim() {
        "" => "stranger",
        trimmed => trimmed,
    };
    // `format!` is Rust's f-string. It is the only allocation here.
    format!("Hello, {name}!")
}

/// The first character of every word, in upper case.
pub fn initials(full_name: &str) -> String {
    full_name
        .split_whitespace() // like Python's split() with no argument
        .filter_map(|word| word.chars().next()) // a char, never half of one
        .flat_map(char::to_uppercase) // one char may upper-case to several
        .collect() // the return type says: collect into a String
}
