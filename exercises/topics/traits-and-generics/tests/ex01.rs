use traits_and_generics::ex01::*;

fn rex() -> Dog {
    Dog {
        name: String::from("Rex"),
    }
}

#[test]
fn dog_uses_its_name() {
    assert_eq!(rex().speak(), "Rex says woof", "use `self.name`");
}

#[test]
fn cat_says_meow() {
    assert_eq!(Cat.speak(), "meow", "a cat only says meow");
}

#[test]
fn duet_is_dog_then_cat() {
    assert_eq!(
        duet(&rex(), &Cat),
        "Rex says woof, meow",
        "dog first, then \", \", then cat"
    );
}
