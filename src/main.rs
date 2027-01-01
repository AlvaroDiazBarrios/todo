mod cli;
mod storage;

use cli::Command;
use storage::Storage;
use todo_app::task::Task;

fn main() {
    if let Err(message) = run() {
        eprintln!("{message}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let command = cli::parse()?;
    let storage = Storage::new()?;
    let mut list = storage.load()?;

    match command {
        Command::Add { task, tags } => {
            list.add(&task, tags)?;
            storage.save(&list)?;
        }
        Command::Remove(id) => {
            list.remove(id)?;
            storage.save(&list)?;
        }
        Command::List { all } => {
            print_list(list.all(), all);
        }
        Command::Edit(id, task) => {
            list.edit_task(id, &task)?;
            storage.save(&list)?;
        }
        Command::Done(id) => {
            list.complete(id)?;
            storage.save(&list)?;
        }
        Command::Reopen(id) => {
            list.reopen(id)?;
            storage.save(&list)?;
        }
        Command::Clear => {
            list.clear_completes();
            storage.save(&list)?;
        }
        Command::Help(message) => {
            println!("{message}");
        }
    }

    Ok(())
}

fn print_list(tasks: &[Task], all: bool) {
    for (number, task) in tasks.iter().filter(|t| !t.is_done()).enumerate() {
        let number = number + 1;
        println!("{} [ ] {}", number, task.description())
    }

    if all {
        println!("\nDone:");
        for (number, task) in tasks.iter().filter(|t| t.is_done()).enumerate() {
            let number = number + 1;
            println!("{} [X] {}", number, task.description())
        }
    }
}
