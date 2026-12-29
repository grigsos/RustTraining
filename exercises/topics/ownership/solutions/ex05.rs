//! Solution 05: a first look at `Box` and `Rc`.

use std::rc::Rc;

/// A linked list: either nothing, or a number and the rest of the list.
#[derive(Debug, PartialEq)]
pub enum Chain {
    End,
    Link(i32, Box<Chain>),
}

/// `rest` moves into the box; the new link owns the box.
pub fn push_front(number: i32, rest: Chain) -> Chain {
    Chain::Link(number, Box::new(rest))
}

/// Matching on `&Chain` borrows the parts: nothing moves.
pub fn total(chain: &Chain) -> i32 {
    match chain {
        Chain::End => 0,
        // `rest` is a `&Box<Chain>`, which works where a `&Chain` is wanted.
        Chain::Link(number, rest) => number + total(rest),
    }
}

/// `Rc::clone` copies the pointer and adds one to the count. Cheap.
pub fn share(songs: &Rc<Vec<String>>) -> (Rc<Vec<String>>, Rc<Vec<String>>) {
    (Rc::clone(songs), Rc::clone(songs))
}

/// The count drops by itself when an owner goes out of scope.
pub fn owners(songs: &Rc<Vec<String>>) -> usize {
    Rc::strong_count(songs)
}
