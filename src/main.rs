mod cli;
mod storage;

use cli::Command;
use storage::Storage;
use todo_app::task::TaskList;

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let command = cli::parse()?;
    let storage = Storage::new()?;
    let mut list: TaskList = storage.load()?;

    match command {
        Command::Add(task) => {
            list.add(&task)?;
            storage.save(list)?;
        }
        Command::Remove(id) => {
            let removed_task = list.remove(id)?;
            storage.save(list)?;
            println!("Removed: {}", removed_task.description());
        }
        Command::List => {
            let tasks = list.all();

            for (number, task) in tasks.iter().enumerate() {
                println!("{} {}", number + 1, task.description())
            }
        }
    }

    Ok(())
}
