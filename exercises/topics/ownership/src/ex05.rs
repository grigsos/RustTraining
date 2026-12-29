//! Exercise 05: a first look at `Box` and `Rc`.
//!
//! `Box<T>` owns one value stored on the heap. A type that contains itself needs
//! it, so that its size is known. `Rc<T>` ("reference counted") lets one value
//! have SEVERAL owners, like every Python object does.
//!
//! Python equivalent:
//!
//! ```text
//! def total(chain):                # chain is None or (number, chain)
//!     if chain is None:
//!         return 0
//!     number, rest = chain
//!     return number + total(rest)
//!
//! songs = ["intro", "outro"]
//! alice = songs                    # same list, not a copy
//! bob = songs
//! sys.getrefcount(songs)           # Rc::strong_count is the Rust cousin
//! ```
//!
//! Run: `cargo test --offline -p ownership --test ex05`

use std::rc::Rc;

/// A linked list: either nothing, or a number and the rest of the list.
#[derive(Debug, PartialEq)]
pub enum Chain {
    End,
    Link(i32, Box<Chain>),
}

/// A new chain with `number` in front of `rest`.
pub fn push_front(number: i32, rest: Chain) -> Chain {
    todo!()
}

/// The sum of all numbers in the chain. Borrow it, do not consume it.
/// Use `match`, and call `total` again for the rest.
pub fn total(chain: &Chain) -> i32 {
    todo!()
}

/// Gives two more owners of the same list, without copying the songs.
pub fn share(songs: &Rc<Vec<String>>) -> (Rc<Vec<String>>, Rc<Vec<String>>) {
    todo!()
}

/// How many owners does this list have right now?
pub fn owners(songs: &Rc<Vec<String>>) -> usize {
    todo!()
}
