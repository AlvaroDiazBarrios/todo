use std::env;

pub enum Command {
    Add(String),
    Remove(usize),
    List,
}

const HELP_MSG: &str = "Usage: todo [COMMAND] [ARGUMENT]
Avalible commands:
- add [TASK]
- ls
- rm  [INDEX]
- help
";

pub fn parse() -> Result<Command, String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    match args.as_slice() {
        ["add", task @ ..] if !task.is_empty() => Ok(Command::Add(task.join(" "))),
        ["rm", id] => id
            .parse()
            .map(Command::Remove)
            .map_err(|_| format!("Invalid index: {id}")),
        ["ls"] => Ok(Command::List),
        _ => Err(HELP_MSG.to_string()),
    }
}
