use std::{env, process};

pub enum Command {
    Add(String),
    Remove(usize),
    List,
}

const HELP_MSG: &str = "Usage: todo [COMMAND] [ARGUMENT]
Avalible commands:
- add [TASK]
- list
- rm  [INDEX]
- help
";

pub fn parse() -> Result<Command, String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    match args.as_slice() {
        ["add", task @ ..] if !task.is_empty() => Ok(Command::Add(task.join(" "))),
        _ => Err(HELP_MSG.to_string()),
    }
}

