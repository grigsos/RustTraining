use enums::ex05::*;

#[test]
fn parses_commands() {
    assert_eq!(
        parse_command("up 3"),
        Some(Command::Up(3)),
        "up with a number"
    );
    assert_eq!(
        parse_command("down 10"),
        Some(Command::Down(10)),
        "down too"
    );
    assert_eq!(
        parse_command("home"),
        Some(Command::Home),
        "no number needed"
    );
}

#[test]
fn rejects_bad_lines() {
    assert_eq!(parse_command("up"), None, "the number is missing");
    assert_eq!(parse_command("up high"), None, "'high' is not a number");
    assert_eq!(parse_command("left 2"), None, "'left' is not a command");
    assert_eq!(parse_command(""), None, "an empty line");
}

#[test]
fn follows_commands() {
    assert_eq!(final_height(&["up 5", "down 2"]), 3, "5 - 2");
}

#[test]
fn home_resets() {
    assert_eq!(final_height(&["up 5", "home", "up 1"]), 1, "home goes to 0");
}

#[test]
fn skips_nonsense() {
    assert_eq!(
        final_height(&["jump", "down 4", "up x"]),
        -4,
        "only one is valid"
    );
}
