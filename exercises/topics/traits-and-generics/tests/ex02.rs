use traits_and_generics::ex02::*;

fn ada() -> Person {
    Person {
        first: String::from("Ada"),
    }
}

#[test]
fn names() {
    assert_eq!(ada().name(), "Ada", "a person's name is `first`");
    assert_eq!(Robot { id: 7 }.name(), "unit 7", "robots are \"unit <id>\"");
}

#[test]
fn person_uses_default_greet() {
    assert_eq!(ada().greet(), "Hello, Ada!", "check the default method");
}

#[test]
fn robot_overrides_greet() {
    assert_eq!(
        Robot { id: 7 }.greet(),
        "BEEP. unit 7 online.",
        "`Robot` needs its own `greet`"
    );
}
