//! Exercise 05: `let ... else`, with an enum and `Option` together.
//!
//! Goal: turn text commands such as "up 3" into an enum, then follow them.
//! `let Some(x) = ... else { return None; };` keeps the successful path
//! unindented and leaves early when the pattern does not match.
//!
//! Two helpers you need:
//! - `line.split_once(' ')` gives `Some((before, after))`, or `None` if there
//!   is no space.
//! - `text.parse::<i32>().ok()` gives `Some(number)`, or `None` if the text is
//!   not a number.
//!
//! Python equivalent:
//!
//! ```text
//! def parse_command(line):
//!     if line == "home":
//!         return Home()
//!     word, space, number = line.partition(" ")
//!     if not space:
//!         return None
//!     try:
//!         n = int(number)
//!     except ValueError:
//!         return None
//!     match word:
//!         case "up": return Up(n)
//!         case "down": return Down(n)
//!         case _: return None
//!
//! def final_height(lines):
//!     height = 0
//!     for line in lines:
//!         match parse_command(line):
//!             case Up(n): height += n
//!             case Down(n): height -= n
//!             case Home(): height = 0
//!             case None: pass
//!     return height
//! ```
//!
//! Run: `cargo test --offline -p enums --test ex05`

#[derive(Debug, PartialEq)]
pub enum Command {
    Up(i32),
    Down(i32),
    Home,
}

/// "home", "up N" or "down N". Anything else is `None`.
pub fn parse_command(line: &str) -> Option<Command> {
    todo!()
}

/// Start at height 0 and follow every line. Skip lines that are not commands.
pub fn final_height(lines: &[&str]) -> i32 {
    todo!()
}
