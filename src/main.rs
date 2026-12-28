mod cli;
mod storage;

use cli::Command;
use storage::Storage;

fn main() {
    let command = match cli::parse() {
        Ok(c) => c,
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    };

    let storage = match Storage::new() {
        Ok(s) => s,
        Err(message) => {
            eprint!("{message}");
            std::process::exit(1);
        }
    };

    let mut list = match storage.load() {
        Ok(l) => l,
        Err(message) => {
            eprint!("{message}");
            std::process::exit(1);
        }
    };

    match command {
        Command::Add(task) => {
            if let Err(message) = list.add(&task) {
                eprint!("{message}");
                std::process::exit(1);
            }

            if let Err(message) = storage.save() {
                eprint!("{message}");
                std::process::exit(1);
            }
        }
        Command::Remove(id) => match list.remove(id) {
            Ok(removed_task) => {
                println!("Removed: {}", removed_task.description());

                if let Err(message) = storage.save() {
                    eprint!("{message}");
                    std::process::exit(1);
                }
            }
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
