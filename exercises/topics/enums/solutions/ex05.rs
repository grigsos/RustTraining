//! Solution 05: `let ... else`, with an enum and `Option` together.

#[derive(Debug, PartialEq)]
pub enum Command {
    Up(i32),
    Down(i32),
    Home,
}

/// Read one command, if the line is one.
// Clippy would use `?` here; we spell out `let else` to practise it.
#[allow(clippy::question_mark)]
pub fn parse_command(line: &str) -> Option<Command> {
    if line == "home" {
        return Some(Command::Home);
    }
    // The `else` block must leave the function (or the loop). After this line,
    // `word` and `number` are ordinary variables.
    let Some((word, number)) = line.split_once(' ') else {
        return None;
    };
    let Some(n) = number.parse::<i32>().ok() else {
        return None;
    };
    // Later you will meet `?`, a shorter way to write these two early returns.
    match word {
        "up" => Some(Command::Up(n)),
        "down" => Some(Command::Down(n)),
        _ => None,
    }
}

/// The height after following all the commands.
pub fn final_height(lines: &[&str]) -> i32 {
    let mut height = 0;
    for line in lines {
        // `let else` also works in a loop, with `continue`.
        let Some(command) = parse_command(line) else {
            continue;
        };
        match command {
            Command::Up(n) => height += n,
            Command::Down(n) => height -= n,
            Command::Home => height = 0,
        }
    }
    height
}
