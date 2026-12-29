use traits_and_generics::ex03::*;

fn v(major: u32, minor: u32) -> Version {
    Version { major, minor }
}

#[test]
fn display() {
    assert_eq!(v(1, 4).to_string(), "v1.4", "`to_string` uses `Display`");
    assert_eq!(format!("{}", v(0, 12)), "v0.12", "no padding with zeros");
}

#[test]
fn newest_compares_major_first() {
    assert_eq!(newest(&v(2, 0), &v(1, 9)), v(2, 0), "2.0 beats 1.9");
    assert_eq!(newest(&v(1, 2), &v(1, 10)), v(1, 10), "10 is more than 2");
}

#[test]
fn up_to_date() {
    assert_eq!(
        upgrade_message(&v(3, 1), &v(3, 1)),
        "v3.1 is up to date",
        "equal versions"
    );
}

#[test]
fn needs_upgrade() {
    assert_eq!(
        upgrade_message(&v(3, 1), &v(3, 2)),
        "v3.1 -> v3.2",
        "old on the left, new on the right"
    );
}
