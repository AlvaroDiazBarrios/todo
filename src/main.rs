mod cli;
mod storage;

use cli::Command;
use storage::Storage;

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
        Command::Add(task) => {
            list.add(&task)?;
            storage.save(&list)?;
        }
        Command::Remove(id) => {
            list.remove(id)?;
            storage.save(&list)?;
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
