//! The expense tracker you built in stage 05, as a tiny interactive program.
//!
//! Run: `cargo run --offline -p capstone`

use capstone::ex05::{Expense, run_command};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut expenses: Vec<Expense> = Vec::new();
    println!("Commands: add, list, total, summary, remove, save, load, quit");
    println!("Try: add 3.20 food airport coffee");
    loop {
        print!("> ");
        // `print!` has no newline, so push the prompt out before waiting.
        io::stdout().flush()?;
        let mut line = String::new();
        // Reading 0 bytes means end of input (Ctrl-D).
        if io::stdin().read_line(&mut line)? == 0 {
            break;
        }
        match line.trim() {
            "" => continue,
            "quit" => break,
            command => match run_command(&mut expenses, command) {
                Ok(reply) => println!("{reply}"),
                Err(error) => println!("error: {error}"),
            },
        }
    }
    Ok(())
}
