//! Solution 01: define a trait, then implement it.

/// Anything that can make its sound.
pub trait Speak {
    // No body here: every type has to write its own.
    fn speak(&self) -> String;
}

pub struct Dog {
    pub name: String,
}

// A struct with no fields is allowed.
pub struct Cat;

impl Speak for Dog {
    fn speak(&self) -> String {
        format!("{} says woof", self.name)
    }
}

impl Speak for Cat {
    fn speak(&self) -> String {
        // A `&str` is not a `String`, so convert it.
        String::from("meow")
    }
}

/// Both sounds, the dog first.
pub fn duet(dog: &Dog, cat: &Cat) -> String {
    format!("{}, {}", dog.speak(), cat.speak())
}
