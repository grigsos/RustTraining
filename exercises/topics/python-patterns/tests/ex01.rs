use python_patterns::ex01::*;

#[test]
fn new_book_is_unread() {
    let book = Book::new("Dune", "Frank Herbert", 412);
    assert_eq!(book.title, "Dune");
    assert_eq!(book.author, "Frank Herbert");
    assert_eq!(book.pages, 412);
    assert!(!book.read, "a new book starts unread");
}

#[test]
fn summary_line() {
    let book = Book::new("Dune", "Frank Herbert", 412);
    assert_eq!(book.summary(), "Dune by Frank Herbert (412 pages, unread)");
}

#[test]
fn finished_returns_a_changed_copy() {
    let book = Book::new("Emma", "Jane Austen", 474);
    let done = book.finished();
    assert!(done.read, "the copy is marked as read");
    assert!(!book.read, "the original must not change");
    assert_eq!(done.title, book.title, "other fields are copied");
    assert!(done.summary().ends_with("read)"));
}

#[test]
fn draft_uses_defaults() {
    let expected = Book {
        title: "Untitled".to_string(),
        author: String::new(),
        pages: 0,
        read: false,
    };
    assert_eq!(draft("Untitled"), expected, "only the title is set");
}
