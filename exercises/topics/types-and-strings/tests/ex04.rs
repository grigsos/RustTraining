use types_and_strings::ex04::*;

#[test]
fn ascii_has_no_extra_bytes() {
    assert_eq!(extra_bytes("hello"), 0, "each ASCII character is one byte");
}

#[test]
fn accents_and_emoji_take_more_bytes() {
    assert_eq!(extra_bytes("café"), 1, "'é' is 2 bytes");
    assert_eq!(extra_bytes("hi 🦀"), 3, "the crab is 4 bytes");
}

#[test]
fn initials_of_two_names() {
    assert_eq!(initials("Ada", "Lovelace"), "AL", "first char of each name");
    assert_eq!(initials("Émile", "Zola"), "ÉZ", "'É' is one whole char");
}

#[test]
fn initials_with_a_missing_name() {
    assert_eq!(initials("Cher", ""), "C?", "an empty name gives '?'");
}

#[test]
fn shorten_counts_characters() {
    assert_eq!(shorten("héllo", 2), "hé", "keep 2 characters, not 2 bytes");
    assert_eq!(shorten("hi", 10), "hi", "a short string stays whole");
}
