use std::io::{self, Write};
use store::Shadow;

use crate::cli::{Command, ParseError, execute, parse};

mod cli;

fn main() -> anyhow::Result<()> {
    let mut db = Shadow::new();
    loop {
        print!("> ");
        io::stdout().flush()?;
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            break;
        }
        match parse(&line) {
            Ok(Command::Exit) => break,
            Ok(cmd) => println!("{}", execute(&mut db, cmd)),
            Err(ParseError::Empty) => continue,
            Err(e) => println!("error: {e}"),
        };
    }

    Ok(())
}
