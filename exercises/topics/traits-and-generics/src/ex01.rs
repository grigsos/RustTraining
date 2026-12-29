//! Exercise 01: define a trait, then implement it.
//!
//! Goal: give two different types the same method. A `trait` names the
//! methods, and each `impl Trait for Type` block writes them for one type.
//!
//! Python equivalent:
//!
//! ```text
//! class Speak(Protocol):
//!     def speak(self) -> str: ...
//!
//! class Dog:
//!     def __init__(self, name): self.name = name
//!     def speak(self): return f"{self.name} says woof"
//!
//! class Cat:
//!     def speak(self): return "meow"
//!
//! def duet(dog, cat):
//!     return f"{dog.speak()}, {cat.speak()}"
//! ```
//!
//! Run: `cargo test --offline -p traits-and-generics --test ex01`

/// Anything that can make its sound.
pub trait Speak {
    fn speak(&self) -> String;
}

pub struct Dog {
    pub name: String,
}

pub struct Cat;

impl Speak for Dog {
    /// "<name> says woof"
    fn speak(&self) -> String {
        todo!()
    }
}

impl Speak for Cat {
    /// "meow"
    fn speak(&self) -> String {
        todo!()
    }
}

/// Both sounds, the dog first, separated by ", ".
pub fn duet(dog: &Dog, cat: &Cat) -> String {
    todo!()
}
