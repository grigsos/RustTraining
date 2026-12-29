//! Solution 02: default methods.

pub trait Greet {
    /// Required: every type must write this.
    fn name(&self) -> String;

    /// Default: types get this for free.
    fn greet(&self) -> String {
        // A default method may call the required ones.
        format!("Hello, {}!", self.name())
    }
}

pub struct Person {
    pub first: String,
}

pub struct Robot {
    pub id: u32,
}

impl Greet for Person {
    fn name(&self) -> String {
        // `self` is only borrowed, so hand out a copy of the text.
        self.first.clone()
    }
}

impl Greet for Robot {
    fn name(&self) -> String {
        format!("unit {}", self.id)
    }

    // Writing the method again replaces the default for `Robot` only.
    fn greet(&self) -> String {
        format!("BEEP. {} online.", self.name())
    }
}
