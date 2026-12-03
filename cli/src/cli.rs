use std::fmt;

use store::Shadow;

pub enum Command {
    Put { key: Vec<u8>, value: Vec<u8> },
    Get { key: Vec<u8> },
    Del { key: Vec<u8> },
    Exit,
}

#[derive(Debug)]
pub enum ParseError {
    Empty,
    UnknownCommand(String),
    MissingArg(&'static str),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "empty input"),
            ParseError::UnknownCommand(c) => write!(f, "unknown command: {c}"),
            ParseError::MissingArg(a) => write!(f, "missing argument: {a}"),
        }
    }
}

// converting `?` it into anyhow::Error
impl std::error::Error for ParseError {}

pub fn parse(line: &str) -> Result<Command, ParseError> {
    let (verb, rest) = next_word(line);
    let (key, value) = next_word(rest);
    let value = value.trim();

    match verb {
        "" => Err(ParseError::Empty),
        "exit" => Ok(Command::Exit),
        "get" | "del" | "put" if key.is_empty() => Err(ParseError::MissingArg("key")),
        "get" => Ok(Command::Get { key: key.into() }),
        "del" => Ok(Command::Del { key: key.into() }),
        "put" if value.is_empty() => Err(ParseError::MissingArg("value")),
        "put" => Ok(Command::Put {
            key: key.into(),
            value: value.into(),
        }),
        other => Err(ParseError::UnknownCommand(other.to_string())),
    }
}

/// splitting the first word, skipping whitespace.
fn next_word(s: &str) -> (&str, &str) {
    let s = s.trim_start();
    s.split_once(char::is_whitespace).unwrap_or((s, ""))
}

pub fn execute(db: &mut Shadow, cmd: Command) -> String {
    match cmd {
        Command::Put { key, value } => match db.put(key, value) {
            Ok(_) => "OK".into(),
            Err(e) => format!("Err {e}"),
        },
        Command::Get { key } => match db.get(&key) {
            Ok(Some(value)) => String::from_utf8_lossy(&value).into_owned(),
            Ok(None) => "(nil)".into(),
            Err(e) => format!("Err {e}"),
        },
        Command::Del { key } => match db.remove(&key) {
            Ok(Some(_)) => "OK".into(),
            Ok(None) => "(nil)".into(),
            Err(e) => format!("Err {e}"),
        },
        Command::Exit => "bye".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_put_keeps_spaces_in_value() {
        assert!(matches!(
            parse("put k hello world"),
            Ok(Command::Put { ref key, ref value }) if key == b"k" && value == b"hello world"
        ));
    }

    #[test]
    fn parse_ignores_extra_whitespace() {
        assert!(matches!(
            parse("  put   k    spaced   out  \n"),
            Ok(Command::Put { ref key, ref value }) if key == b"k" && value == b"spaced   out"
        ));
    }

    #[test]
    fn parse_rejects_unknown_and_missing_args() {
        assert!(matches!(parse("foo k"), Err(ParseError::UnknownCommand(ref c)) if c == "foo"));
        assert!(matches!(parse("get"), Err(ParseError::MissingArg("key"))));
        assert!(matches!(parse("put k"), Err(ParseError::MissingArg("value"))));
        assert!(matches!(parse("   \n"), Err(ParseError::Empty)));
    }

    #[test]
    fn execute_get_missing_prints_nil() {
        let mut db = Shadow::new();
        assert_eq!(execute(&mut db, Command::Get { key: b"nope".to_vec() }), "(nil)");
    }
}
