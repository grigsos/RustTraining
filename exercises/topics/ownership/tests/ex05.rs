use ownership::ex05::*;
use std::rc::Rc;

#[test]
fn push_front_builds_a_link() {
    let got = push_front(1, Chain::End);
    let want = Chain::Link(1, Box::new(Chain::End));
    assert_eq!(got, want, "one link, then the end");
}

#[test]
fn total_adds_every_link() {
    let chain = push_front(1, push_front(2, push_front(3, Chain::End)));
    assert_eq!(total(&chain), 6, "1 + 2 + 3");
    assert_eq!(total(&chain), 6, "borrowing means we can ask twice");
}

#[test]
fn empty_chain_is_zero() {
    assert_eq!(total(&Chain::End), 0, "nothing to add");
}

#[test]
fn sharing_does_not_copy() {
    let songs = Rc::new(vec!["intro".to_string()]);
    let (a, b) = share(&songs);
    assert!(
        Rc::ptr_eq(&songs, &a),
        "`a` must be the same list, not a copy"
    );
    assert!(
        Rc::ptr_eq(&songs, &b),
        "`b` must be the same list, not a copy"
    );
}

#[test]
fn owners_are_counted() {
    let songs = Rc::new(vec!["intro".to_string()]);
    assert_eq!(owners(&songs), 1, "only one owner at the start");
    {
        let _pair = share(&songs);
        assert_eq!(owners(&songs), 3, "the original plus two");
    }
    assert_eq!(owners(&songs), 1, "the two were dropped at the brace");
}
