mod cli;

use cli::Command;
use todo_app::task::TaskList;

fn main() {
    let command = match cli::parse() {
        Ok(c) => c,
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    };

    let mut list = TaskList::default();

    match command {
        Command::Add(task) => {
            if let Err(message) = list.add(&task) {
                eprint!("{message}");
                std::process::exit(1);
            }
        }
        Command::Remove(id) => println!("Removing: {id}"),
        Command::List => {
            let tasks = list.all();

            for (number, task) in tasks.iter().enumerate() {
                let description = task.description();
                println!("{number} {description}")
            }
        }
    }
}
