//! Exercise 02: default methods.
//!
//! Goal: write a method once, in the trait, and let types reuse it or
//! replace it.
//!
//! Python equivalent:
//!
//! ```text
//! class Greet(ABC):
//!     @abstractmethod
//!     def name(self) -> str: ...
//!
//!     def greet(self) -> str:
//!         return f"Hello, {self.name()}!"
//!
//! class Person(Greet):
//!     def __init__(self, first): self.first = first
//!     def name(self): return self.first
//!
//! class Robot(Greet):
//!     def __init__(self, id): self.id = id
//!     def name(self): return f"unit {self.id}"
//!     def greet(self): return f"BEEP. {self.name()} online."
//! ```
//!
//! Run: `cargo test --offline -p traits-and-generics --test ex02`

pub trait Greet {
    /// Required: every type must write this.
    fn name(&self) -> String;

    /// Default: "Hello, <name>!"
    fn greet(&self) -> String {
        todo!()
    }
}

pub struct Person {
    pub first: String,
}

pub struct Robot {
    pub id: u32,
}

impl Greet for Person {
    /// The person's first name. Keep the default `greet`.
    fn name(&self) -> String {
        todo!()
    }
}

impl Greet for Robot {
    /// "unit <id>"
    fn name(&self) -> String {
        todo!()
    }

    /// Replaces the default: "BEEP. <name> online."
    fn greet(&self) -> String {
        todo!()
    }
}
