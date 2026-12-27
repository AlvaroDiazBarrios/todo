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
    list.add("Task 1").unwrap();
    list.add("Task 2").unwrap();
    list.add("Task 3").unwrap();
    list.add("Task 4").unwrap();

    match command {
        Command::Add(task) => {
            if let Err(message) = list.add(&task) {
                eprint!("{message}");
                std::process::exit(1);
            }
        }
        Command::Remove(id) => match list.remove(id) {
            Ok(removed_task) => println!("Removed: {}", removed_task.description()),
            Err(message) => {
                eprint!("{message}");
                std::process::exit(1);
            }
        },
        Command::List => {
            let tasks = list.all();

            for (number, task) in tasks.iter().enumerate() {
                println!("{} {}", number + 1, task.description())
            }
        }
    }
}
