use std::env;

pub enum Command {
    Add(String),
    Remove(usize),
    List { all: bool },
    Edit(usize, String),
    Done(usize),
    Reopen(usize),
    Help(String),
}

const HELP_MSG: &str = "Usage: todo <COMMAND> [ARGS]
Available commands:
- add <task>            Adds a new task.
- list [all]            Lists undone task (with all, lists also done tasks).
- rm <id>               Removes a task by index.
- edit <id> <task>      Edits a task by index.
- done <id>             Marks a task as done by index.
- reopen <id>           Reopens a task by index.
- help                  Shows this message.
";

pub fn parse() -> Result<Command, String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    match args.as_slice() {
        ["add", task @ ..] => {
            let task = check_for_task(task)?;
            Ok(Command::Add(task))
        }
        ["rm", id] => map_index(id, Command::Remove),
        ["list", "all"] => Ok(Command::List { all: true }),
        ["list"] => Ok(Command::List { all: false }),
        ["edit", id, task @ ..] => {
            let task = check_for_task(task)?;
            let id = parse_id(id)?;
            Ok(Command::Edit(id, task))
        }
        ["done", id] => map_index(id, Command::Done),
        ["reopen", id] => map_index(id, Command::Reopen),
        ["help"] => Ok(Command::Help(HELP_MSG.to_string())),
        _ => Err(HELP_MSG.to_string()),
    }
}

fn map_index(id: &str, command: fn(usize) -> Command) -> Result<Command, String> {
    parse_id(id).map(command)
}

fn check_for_task(task: &[&str]) -> Result<String, String> {
    let task = task.join(" ");

    if task.trim().is_empty() {
        return Err("Please provide a task description".to_string());
    }
    Ok(task)
}

fn parse_id(id: &str) -> Result<usize, String> {
    id.parse().map_err(|_| format!("Invalid index: {id}"))
}
