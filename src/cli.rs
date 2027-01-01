use std::{env, iter, str::FromStr};

pub enum Command {
    Add { task: String, tags: Vec<String> },
    Remove(usize),
    List { all: bool },
    Edit(usize, String),
    Done(usize),
    Reopen(usize),
    Clear,
    Help(String),
}

const HELP_MSG: &str = "Usage: todo <COMMAND> [ARGS]
Available commands:
- add <task>            Adds a new task.
- list [all]            Lists active tasks (with all, lists also done tasks).
- rm <id>               Removes active task.
- edit <id> <task>      Edits active task.
- done <id>             Marks active task as done.
- reopen <id>           Reopens done task.
- clear                 Removes all done tasks.
- help                  Shows this message.
";

pub fn parse() -> Result<Command, String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    match args.as_slice() {
        ["add", content @ ..] => {
            let (task, tags) = parse_content(content)?;
            Ok(Command::Add { task, tags })
        }
        ["rm", id] => map_index(id, Command::Remove),
        ["list", "all"] => Ok(Command::List { all: true }),
        ["list"] => Ok(Command::List { all: false }),
        ["edit", id, task @ ..] => {
            let (task, tags) = parse_content(task)?;
            let id = parse_id(id)?;
            Ok(Command::Edit(id, task))
        }
        ["done", id] => map_index(id, Command::Done),
        ["reopen", id] => map_index(id, Command::Reopen),
        ["clear"] => Ok(Command::Clear),
        ["help"] => Ok(Command::Help(HELP_MSG.to_string())),
        _ => Err(HELP_MSG.to_string()),
    }
}

fn map_index(id: &str, command: fn(usize) -> Command) -> Result<Command, String> {
    parse_id(id).map(command)
}

fn parse_content(content: &[&str]) -> Result<(String, Vec<String>), String> {
    let (tags, task): (Vec<&str>, Vec<&str>) =
        content.iter().copied().partition(|w| w.starts_with("@"));
    if task.is_empty() {
        return Err("Please provide a task description".to_string());
    }

    let task = task.join(" ");
    let tags: Vec<String> = tags.into_iter().map(|w| w.to_string()).collect();
    Ok((task, tags))
}

fn parse_id(id: &str) -> Result<usize, String> {
    id.parse().map_err(|_| format!("Invalid index: {id}"))
}
